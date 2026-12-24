//! One attack for everybody on a server (alien invasions rung 5a, docs/design/alien-invasions.md, section 10):
//! the server's own `ShipAttacks`, and games that hear nothing but what it sends. Since rungs 5b to 5d it has the
//! attackers walk, and each game draws them from what comes down its own line, as slow as that is, and strikes them.

use super::*;
use crate::relay::handlers::attacks::{in_the_mall as point, shipped, Here, ShipAttacks};
use glam::Vec3;
use humanity_core::ecs::systems::System;
use humanity_systems::attack_jobs::{self as jobs, Jobs};
use humanity_systems::attacks::{Ask, BodyIs, AttackGround, AttackSystem, Practice, Runs, Stage, Way, Ways, ME, WAYS_KEY};
use humanity_core::ecs::components::{Controllable, Dead, Health, Name, OtherPerson, StatusEffects, Transform, EYE_HEIGHT_M};
use humanity_systems::attack_guns::{self, Guns};
use humanity_systems::attack_seen::Theirs;
use humanity_systems::combat::damage::DamageEvent;
use humanity_systems::combat::{self, Weapon};
use humanity_systems::harm::Harm;
use humanity_systems::hit_feel::{self, Hit, What};
use humanity_systems::notices;
use std::collections::VecDeque;
use std::sync::Mutex;

const DT: f32 = 0.1;
/// Frames a second, and in one step of the server.
const FPS: f32 = 60.0;
const FRAMES: usize = 6;

/// A person and their game, whose home's metres begin somewhere of its own.
struct Game {
    key: &'static str,
    who: u64,
    /// Their feet, in the ship's metres.
    at: Vec3,
    data: DataStore,
    system: AttackSystem,
    combat: combat::CombatSystem,
    sync: crate::net::sync::NetSyncSystem,
    world: hecs::World,
    me: hecs::Entity,
    home: Vec3,
    said: Vec<String>,
    felt: Vec<Hit>,
    loot: usize,
    /// How long their line takes one way, seconds; and what is on its way to them and from them, each with when it arrives.
    line_s: f32,
    down: VecDeque<(f32, Down)>,
    up: VecDeque<(f32, Value)>,
}

/// What comes down somebody's line.
enum Down {
    Picture(Vec<u8>),
    Word(Value),
}

fn game(key: &'static str, who: u64, at: Vec3) -> Game {
    let mut data = DataStore::new();
    let dir = humanity_core::storage::data_dir();
    attacks::load(&mut data, &dir);
    let creatures = humanity_systems::livestock::CreatureRegistry::from_csv(&std::fs::read(dir.join("creatures.csv")).unwrap()).unwrap();
    data.insert("creature_registry", creatures);
    notices::register(&mut data);
    attacks::register(&mut data);
    data.insert(humanity_systems::harm::KEY, Harm::Combat);
    data.insert("damage_events", Mutex::new(Vec::<(u64, DamageEvent)>::new()));
    data.insert("loot_drops", Mutex::new(Vec::<(String, u32)>::new()));
    data.insert(hit_feel::KEY_HITS, Mutex::new(Vec::<Hit>::new()));
    let home = Vec3::new(who as f32 * 1000.0, 3.0, 0.0);
    let mut world = hecs::World::new();
    let me = world.spawn((Controllable, Transform::default(), Health { current: 100.0, max: 100.0 }, StatusEffects::default()));
    let places = attack_told::places(data.get::<Ways>(WAYS_KEY).unwrap(), |id| (id == "mall").then(|| point((0.0, 0.0)) - home));
    data.insert(AttackGround::KEY, AttackGround { runs: Runs::Told, people: vec![(ME, at - home)], places, ..Default::default() });
    Game { key, who, at, data, system: AttackSystem::default(), combat: combat::CombatSystem::new(), sync: crate::net::sync::NetSyncSystem::new(), world, me, home, said: Vec::new(), felt: Vec::new(), loot: 0, line_s: 0.0, down: VecDeque::new(), up: VecDeque::new() }
}

impl Game {
    fn with<R>(&self, f: impl FnOnce(&mut attacks::Attacks) -> R) -> R {
        attacks::with(&self.data, f).unwrap()
    }

    fn tick(&mut self, dt: f32) {
        self.data.insert(humanity_systems::ai::PLAYER_FEET_KEY, self.at - self.home);
        crate::engine::attackers::let_the_watch_go(&mut self.world, &self.data);
        self.sync.tick(&mut self.world, dt, &self.data);
        self.system.tick(&mut self.world, dt, &self.data);
        self.combat.tick(&mut self.world, dt, &self.data);
        self.said.extend(notices::take_said(&self.data));
        self.felt.append(&mut self.data.get::<Mutex<Vec<Hit>>>(hit_feel::KEY_HITS).unwrap().lock().unwrap());
        self.loot += self.data.get::<Mutex<Vec<(String, u32)>>>("loot_drops").unwrap().lock().unwrap().drain(..).count();
    }

    /// Everything that has arrived by `t`, in the order it was sent.
    fn hear(&mut self, t: f32) {
        while self.down.front().is_some_and(|(due, _)| *due <= t) {
            match self.down.pop_front().unwrap().1 {
                Down::Picture(b) => crate::engine::attackers::take(&mut self.world, &self.data, &Seen::read(&b).expect("a whole picture"), self.sync.clock_s()),
                Down::Word(v) if v["type"] == "game_struck" => people_blows::take(&self.world, &self.data, Some(self.who), &serde_json::from_value::<Vec<people::Blow>>(v["blows"].clone()).unwrap(), |_| false),
                Down::Word(v) => assert!(on_game_message(&self.data, &v, true)),
            }
        }
    }

    /// Every attacker here that is up: its place among them, its body, and where it is drawn, in the ship's metres.
    fn sees(&self) -> Vec<(usize, hecs::Entity, Vec3)> {
        let mut q = self.world.query::<(hecs::Entity, &Theirs, &Transform)>();
        let mut all: Vec<_> = q.iter().map(|(e, i, t)| (i.0, e, t.position + self.home)).collect();
        all.sort_by_key(|(i, ..)| *i);
        all
    }

    fn health(&self) -> f32 {
        self.world.get::<&Health>(self.me).unwrap().current
    }

    fn felt(&self, what: What) -> usize {
        self.felt.iter().filter(|h| h.what == what).count()
    }

    /// Somebody else in the shared world, where they stand.
    fn meets(&mut self, who: u64, name: &str, at: Vec3) {
        let t = Transform { position: at - self.home + Vec3::Y * EYE_HEIGHT_M as f32, ..Default::default() };
        self.world.spawn((OtherPerson(who), Name(name.into()), t));
    }

    /// The strike key at another person, and what goes to the server of it.
    fn strikes_person(&mut self, whom: u64, t: f32) {
        let e = self.world.query::<(hecs::Entity, &OtherPerson)>().iter().find(|(_, p)| p.0 == whom).map(|(e, _)| e).expect("they are here");
        combat::player_swing(&mut self.world, &self.data, e, self.at - self.home, &axe(), "Axe");
        self.combat.tick(&mut self.world, 0.0, &self.data);
        for (whom, with) in self.with(|a| std::mem::take(&mut a.at_people)) {
            self.up.push_back((t + self.line_s, people_blows::strike_message(&people::Strike { whom, with })));
        }
    }

    /// The strike key at the nearest of them, and what goes to the server of it.
    fn strikes(&mut self, t: f32) {
        let feet = self.at - self.home;
        let near = |(_, _, at): &(usize, hecs::Entity, Vec3)| at.distance(self.at);
        let Some((_, e, _)) = self.sees().into_iter().min_by(|a, b| near(a).total_cmp(&near(b))) else { return };
        combat::player_swing(&mut self.world, &self.data, e, feet, &axe(), "Axe");
        self.combat.tick(&mut self.world, 0.0, &self.data);
        for (body, with) in self.with(|a| std::mem::take(&mut a.strikes)) {
            let at_ms = crate::engine::attackers::drawn_at_ms(&self.world, body, self.sync.clock_s()).expect("it is here");
            self.up.push_back((t + self.line_s, strike_message(&Strike { body: body as u16, with, at_ms })));
        }
    }
}

fn axe() -> Weapon {
    Weapon { id: Some("axe_0".into()), skill: "impact_weapons".into(), damage: 14.0, range: 2.2 }
}

/// A server and the games on it.
struct Server {
    ship: ShipAttacks,
    games: Vec<Game>,
    /// Bytes sent to each person so far, and how many seconds have gone by.
    bytes: usize,
    biggest: usize,
    t: f32,
    frames: usize,
    /// The attackers' own bytes, and how long each step of the server took while they were about, milliseconds, with when.
    pictures: usize,
    took_ms: Vec<(f64, f32)>,
    /// The health each person was told they lost, by key; and how many strikes landed, and how many did not.
    lost: std::collections::HashMap<String, f32>,
    landed: (usize, usize),
}

impl Server {
    /// Every attack on it is of drones, whose numbers these tests rest on, and nobody stands watch.
    fn new(mut games: Vec<Game>) -> Server {
        games.iter_mut().for_each(|g| attacks::unwatched(&mut g.data));
        let mut s = Server::watched(games);
        s.ship.unwatched();
        s
    }

    /// The same, with the shipped watch at the door.
    fn watched(mut games: Vec<Game>) -> Server {
        games.iter_mut().for_each(|g| attacks::always(&mut g.data, "hive_drone"));
        let mut s = Server::as_shipped(games);
        s.ship.always("hive_drone");
        s
    }

    fn as_shipped(games: Vec<Game>) -> Server {
        let mut ship = ShipAttacks::new(&humanity_core::storage::data_dir(), shipped());
        ship.play_by(&crate::relay::storage::GameplayRules { levels: [(humanity_systems::harm::SETTING.to_string(), "combat".to_string())].into(), ..Default::default() });
        let mut s = Server { ship, games, bytes: 0, biggest: 0, t: 0.0, frames: 0, pictures: 0, took_ms: Vec::new(), lost: Default::default(), landed: (0, 0) };
        s.ship.with(|a| a.only = Some("yard_crate".into()));
        for i in 0..s.games.len() {
            s.welcome(i);
        }
        s
    }

    fn welcome(&mut self, i: usize) {
        on_welcome(&self.games[i].data, &json!({ "type": "game_welcome", "attack": self.ship.welcome() }));
    }

    /// A step of the server, and what it says to whoever it is for, on its way down each person's line.
    fn talk(&mut self) {
        let here: Vec<Here> = self.games.iter().map(|g| Here { key: g.key.into(), who: g.who, eye: g.at + Vec3::Y * humanity_ship::wall_collision::EYE_HEIGHT_M, away: false }).collect();
        let began = std::time::Instant::now();
        let words = self.ship.step(&here, DT);
        let took_ms = began.elapsed().as_secs_f64() * 1000.0;
        if !self.ship.up().is_empty() {
            self.took_ms.push((took_ms, self.t));
        }
        for g in &mut self.games {
            if let Some(b) = self.ship.pictures().get(g.key) {
                self.pictures += b.len();
                g.down.push_back((self.t + g.line_s, Down::Picture(b.clone())));
            }
        }
        for w in words {
            for (_, share) in part::<Vec<(usize, f32)>>(&w.message, "blows").into_iter().flatten() {
                *self.lost.entry(w.to.clone().expect("a blow is one person's")).or_default() += share * 100.0;
            }
            let text = w.message.to_string();
            self.biggest = self.biggest.max(text.len());
            self.bytes += text.len() * if w.to.is_none() { self.games.len() } else { 1 };
            let read: Value = serde_json::from_str(&text).unwrap();
            for g in self.games.iter_mut().filter(|g| w.to.as_deref().is_none_or(|to| to == g.key)) {
                g.down.push_back((self.t + g.line_s, Down::Word(read.clone())));
            }
        }
    }

    /// The same, and a step of every game, whatever its line.
    fn step(&mut self) {
        self.talk();
        for g in &mut self.games {
            g.hear(f32::INFINITY);
            g.tick(DT);
        }
        self.t += DT;
    }

    /// One frame of every game, and every sixth a step of the server. What was sent arrives when it does, in order.
    fn frame(&mut self) {
        let t = self.t;
        for g in &mut self.games {
            while g.up.front().is_some_and(|(due, _)| *due <= t) {
                let (_, v) = g.up.pop_front().unwrap();
                let v: Value = serde_json::from_str(&v.to_string()).unwrap();
                match v["type"].as_str() {
                    Some("game_attack_strike") => match self.ship.strike(g.key, &serde_json::from_value(v).unwrap()) {
                        Ok(()) => self.landed.0 += 1,
                        Err(_) => self.landed.1 += 1,
                    },
                    Some("game_strike_person") => match self.ship.strike_person(g.key, &serde_json::from_value(v).unwrap()) {
                        Ok(()) => self.landed.0 += 1,
                        Err(_) => self.landed.1 += 1,
                    },
                    Some("game_attack_aim") => self.ship.aim(g.key, serde_json::from_value(v).ok()),
                    other => panic!("{other:?}"),
                }
            }
        }
        if self.frames % FRAMES == 0 {
            self.talk();
        }
        for g in &mut self.games {
            g.hear(t);
            g.tick(1.0 / FPS);
        }
        self.frames += 1;
        self.t += 1.0 / FPS;
    }

    /// Start a real one of `count`, whose warning is all but over.
    fn attacked_by(&mut self, count: u32) {
        self.step();
        self.ship.with(|a| (a.ask, a.only) = (Some(Ask::Start), Some("yard_crate".into())));
        self.step();
        self.ship.with(|a| {
            let now = a.now.as_mut().expect("the warning");
            (now.count, now.left_s) = (count, 0.3);
        });
    }

    /// Where the server has each that is up.
    fn has(&self) -> Vec<(usize, Vec3)> {
        self.ship.up()
    }

    fn run(&mut self, seconds: f32) {
        for _ in 0..(seconds / DT).round() as usize {
            self.step();
        }
    }

    /// Game `i` asks for work, as the Use key does it: it starts there at once.
    fn press(&mut self, i: usize, at: Target) -> bool {
        let g = &self.games[i];
        let (ways, all) = (g.data.get::<Ways>(WAYS_KEY).unwrap(), g.data.get::<Jobs>(jobs::KEY).unwrap());
        let started = g.with(|a| jobs::start(a, ME, all, ways, &at, Default::default()));
        let ask = work_message(Some(&at));
        let at: Option<Target> = serde_json::from_value(ask["at"].clone()).unwrap();
        self.ship.work(g.key, at.as_ref());
        started
    }

    fn stage(&self) -> Option<Stage> {
        self.ship.with(|a| a.now.as_ref().map(|n| n.stage))
    }

    /// Every game shows what the server has: the same step, the same door, the same clock.
    fn agree(&self) {
        let of = |a: &mut attacks::Attacks| {
            let now = a.now.as_ref().map(|n| (n.stage, n.forced, n.count, n.door.round() as i32, n.braced.round() as i32));
            (now, a.broken.iter().map(|b| (b.way.clone(), b.steps)).collect::<Vec<_>>(), a.hurt.iter().map(|h| (h.name.clone(), h.seat, h.steps, h.well_s.is_some())).collect::<Vec<_>>())
        };
        let clock = |a: &mut attacks::Attacks| a.now.as_ref().map_or(0.0, |n| n.left_s);
        let (server, left) = (self.ship.with(of), self.ship.with(clock));
        for g in &self.games {
            let theirs = g.with(of);
            // The door's number is up to a second old.
            let door = |x: &(Stage, bool, u32, i32, i32)| (x.0, x.1, x.2);
            assert_eq!(theirs.0.as_ref().map(door), server.0.as_ref().map(door), "{} at {:.1} s", g.key, self.t);
            assert_eq!((&theirs.1, &theirs.2), (&server.1, &server.2), "{} at {:.1} s", g.key, self.t);
            if let (Some(a), Some(b)) = (&theirs.0, &server.0) {
                assert!((a.3 - b.3).abs() <= 60 && (a.4 - b.4).abs() <= 60, "{} at {:.1} s: the door {a:?} and {b:?}", g.key, self.t);
            }
            assert!((g.with(clock) - left).abs() < 0.35, "{} at {:.1} s: {} s left, and {left} on the server", g.key, self.t, g.with(clock));
        }
    }
}

/// The shipped goods door, and a point of the mall in the ship's metres.
fn door() -> Way {
    Ways::from_ron(&std::fs::read(humanity_core::storage::data_dir().join(attacks::WAYS_FILE)).unwrap()).unwrap().get("mall_goods_door").expect("the shipped way in").clone()
}

/// TWO GAMES ON ONE SERVER SEE ONE ATTACK, from its warning to its end: the same step, the same door and the same clock
/// in both at every moment, though neither hears more than the server sends, and that is under a kilobyte a second for
/// each. Two people brace one door; who walks away stops; whoever helped is thanked in their own game,
/// and whoever did not is not. Somebody who comes in half way sees what the others see.
/// RED 2026-12-23 with a game that does not run the clock down: "ada at 1.1 s: 60 s left, and 59.100014 on the server".
#[test]
fn two_games_on_one_server_see_one_attack() {
    let way = door();
    let far = point((20.0, 40.0));
    let mut s = Server::new(vec![game("ada", 11, far), game("ben", 12, far)]);
    s.step();
    s.ship.with(|a| a.ask = Some(Ask::Drill(Some(Practice::Attack))));
    s.run(1.0);
    assert_eq!(s.stage(), Some(Stage::Warning));
    s.agree();
    for g in &s.games {
        assert!(g.said.iter().any(|l| l.contains("drill")), "{} was not told: {:?}", g.key, g.said);
    }
    assert!(!on_game_message(&s.games[0].data, &json!({ "type": "game_ship_air" }), true));

    // Ada walks to the door, and Ben after her: each puts up braces, and both see all of them.
    let brace = || Target::Door(way.id.clone());
    s.games[0].at = point(way.inside);
    s.step();
    assert!(s.press(0, brace()));
    s.run(5.0);
    let at_it = |s: &Server, i: usize| s.games[i].with(|a| a.part(ME).work.as_ref().map(|w| w.done_s));
    assert!(at_it(&s, 0).is_some_and(|d| (d - 5.0).abs() < 0.4), "{:?}", at_it(&s, 0));
    assert!(s.games[1].with(|a| a.busy.contains(&brace())) && at_it(&s, 1).is_none(), "Ben sees somebody at it");
    s.games[1].at = point(way.inside);
    s.step();
    assert!(s.press(1, brace()));
    s.run(16.0);
    let braces = |s: &Server, i: usize| s.games[i].with(|a| a.now.as_ref().map_or(0, |n| jobs::braces(n, s.games[i].data.get::<Jobs>(jobs::KEY).unwrap())));
    assert_eq!((braces(&s, 0), braces(&s, 1)), (3, 3), "two of Ada's and one of Ben's");
    s.agree();
    s.games[1].at = far;
    s.run(0.5);
    assert!(at_it(&s, 1).is_none() && at_it(&s, 0).is_some(), "who walks away stops, and nobody else does");

    // Somebody comes in half way.
    s.games.push(game("cy", 13, far));
    s.welcome(2);
    s.step();
    s.agree();
    assert!(s.games[2].said.is_empty() && s.games[2].with(|a| !a.sounds.iter().any(|(s, _)| *s == attacks::Sound::Alarm)), "nothing of what was before is told again");

    let (from, bytes) = (s.t, s.bytes);
    let mut seen = Vec::new();
    while s.stage().is_some() {
        assert!(s.t < 1200.0, "it never ends: {:?}", s.stage());
        if seen.last() != s.stage().as_ref() {
            seen.extend(s.stage());
        }
        s.step();
        s.agree();
    }
    assert!(seen.contains(&Stage::Breach), "{seen:?}");
    s.run(1.0);
    s.agree();
    let a_second = (s.bytes - bytes) as f32 / (s.t - from) / s.games.len() as f32;
    println!("{a_second:.0} bytes a second for each person, {} the longest", s.biggest);
    assert!(a_second < 1000.0 && s.biggest < 1200, "{a_second} bytes a second, {} the longest", s.biggest);
    let thanked = |g: &Game| g.said.iter().any(|l| l.contains("brace"));
    assert!(thanked(&s.games[0]) && thanked(&s.games[1]) && !thanked(&s.games[2]), "{:?}", s.games.iter().map(|g| &g.said).collect::<Vec<_>>());

    // Out of the server's world, none of it is left; and a game that is not in it takes no word.
    on_welcome(&s.games[0].data, &json!({ "attack": { "told": { "broken": [{ "way": way.id, "mended_in_s": 100.0 }] } } }));
    assert!(s.games[0].with(|a| !a.broken.is_empty()) && attacks::for_save(&s.games[0].data) == attacks::Attacks::default(), "a server's is not saved");
    forget(&s.games[0].data);
    assert_eq!(s.games[0].with(|a| a.clone()), attacks::Attacks::default());
    assert!(on_game_message(&s.games[0].data, &json!({ "type": "game_attack", "told": { "about": 3, "busy": [{ "door": "x" }] } }), false));
    assert_eq!(s.games[0].with(|a| a.clone()), attacks::Attacks::default());
}

/// THE SERVER ASKS WHERE YOU STAND: a game that says it braces the door from across the mall does not, and is
/// told so; nor can one do it from outside. One person's job is not taken from them by another.
/// RED 2026-12-23 with nobody asked where they stand: "from across the mall".
#[test]
fn a_server_asks_where_somebody_stands() {
    let way = door();
    let mut s = Server::new(vec![game("ada", 11, point((20.0, 40.0))), game("ben", 12, point((20.0, 40.0)))]);
    s.step();
    s.ship.with(|a| a.ask = Some(Ask::Drill(Some(Practice::Attack))));
    s.run(1.0);
    let at_it = |s: &Server| s.ship.with(|a| a.at_work().map(|(who, _)| who).collect::<Vec<_>>());
    let mine = |s: &Server, i: usize| s.games[i].with(|a| a.part(ME).work.is_some());
    for (from, whence) in [(point((20.0, 40.0)), "across the mall"), (point(way.outside), "outside")] {
        s.games[0].at = from;
        s.step();
        assert!(s.press(0, Target::Door(way.id.clone())), "its own game thinks it can");
        s.run(0.3);
        assert!(at_it(&s).is_empty() && !mine(&s, 0), "from {whence}");
    }
    // A gun is one person's at a time, wherever there is one.
    let guns = humanity_systems::attack_guns::Guns::from_ron(&std::fs::read(humanity_core::storage::data_dir().join(humanity_systems::attack_guns::FILE)).unwrap()).unwrap();
    let gun = guns.over(&way.id).next().expect("the yard's gun").clone();
    for i in [0, 1] {
        s.games[i].at = point(gun.stand);
    }
    s.step();
    assert!(s.press(0, Target::Gun(gun.id.clone())));
    s.run(0.5);
    assert!(!s.press(1, Target::Gun(gun.id.clone())), "Ben's game knows somebody is at it");
    s.run(0.3);
    assert_eq!(at_it(&s), [11]);
    s.run(20.0);
    assert!(s.games.iter().all(|g| g.with(|a| a.now.as_ref().is_some_and(|n| n.guns.get(&gun.id).is_some_and(|g| g.powered)))), "it is on, for everybody, and has power");
    s.agree();
}

/// THE ROUTER, THE LEAVING AND THE USE KEY USE THIS MODULE (read from the source, as ship_air_events.rs's own is).
/// RED 2026-12-23 with every game taken to be in the shared world: "a game_attack is never routed".
#[test]
fn the_router_and_the_leaving_tell_the_attack() {
    let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT"));
    let read = |f: &str| std::fs::read_to_string(root.join(f)).unwrap();
    let route = read("src/engine/net_route.rs");
    assert!(route.contains("crate::engine::attack_events::on_welcome(&state.data_store, &v)"), "the welcome never tells the attack");
    assert!(route.contains("crate::engine::attack_events::on_game_message(&state.data_store, &v, in_shared_world)"), "a game_attack is never routed");
    assert!(read("src/engine/home_plot.rs").contains("crate::engine::attack_events::forget(&state.data_store)"), "leaving the shared world keeps its attack");
    let net = read("src/engine/frame_net.rs");
    let (pictures, words) = (net.find("crate::engine::attack_events::on_pictures(state, &pictures)"), net.find("for raw in messages"));
    assert!(pictures.is_some() && pictures < words, "where the attackers are is not read, or only after the words that came later");
    assert!(read("src/engine/frame_settles.rs").contains("crate::engine::attack_events::tell(state)"), "whom this person strikes is never said");
}

/// How long each step of an attack lasted, in order, and how it ended.
type Course = (Vec<(Stage, f32)>, Option<attacks::Outcome>, usize);

/// Follow one from its warning on, a tenth of a second at a time: `step` goes on by that much and `with` reads it.
fn course<S>(s: &mut S, mut step: impl FnMut(&mut S), with: impl Fn(&S, &mut dyn FnMut(&mut attacks::Attacks))) -> Course {
    let (mut lasted, mut down): (Vec<(Stage, f32)>, usize) = (Vec::new(), 0);
    loop {
        let (mut stage, mut last) = (None, None);
        with(s, &mut |a| {
            stage = a.now.as_ref().map(|n| n.stage);
            down = down.max(a.now.as_ref().map_or(0, |n| n.bodies.iter().filter(|b| b.is == BodyIs::Down).count()));
            last = a.last;
        });
        let Some(stage) = stage else { return (lasted, last, down) };
        match lasted.last_mut() {
            Some((now, t)) if *now == stage => *t += DT,
            _ => lasted.push((stage, DT)),
        }
        assert!(lasted.iter().map(|(_, t)| t).sum::<f32>() < 900.0, "it never ends: {lasted:?}");
        step(s);
    }
}

/// AN ATTACK ON A SERVER GOES AS ONE IN YOUR OWN WORLD: with as many attackers and nobody near, each step lasts as
/// long and it ends the same way. The walls, the doors and the furniture round the goods door are the
/// same to both, though one reads them from the ship it draws and the other from the files. On neither is one of
/// them past the door while it holds.
/// RED 2026-12-23 with the shut doors left out of the server's walls: three walls that only the game had.
#[test]
fn an_attack_on_a_server_goes_as_one_in_your_own_world() {
    use humanity_systems::ai::CreatureGround;
    let way = door();
    let of_four = |a: &mut attacks::Attacks| {
        let now = a.now.as_mut().expect("the warning");
        (now.count, now.left_s) = (4, 0.5);
    };

    let mut own = crate::engine::sim_verbs::Session::boot(&humanity_core::storage::data_dir()).expect("the homestead entered with no GPU");
    attacks::always(&mut own.state.data_store, "hive_drone");
    attacks::unwatched(&mut own.state.data_store);
    own.handle(r#"{"do":"verbs","verbs":{"spawn_creature":"0"}}"#);
    own.step_for(0.5);
    own.handle(r#"{"do":"verbs","verbs":{"attack":"start:yard_crate"}}"#);
    own.step_for(0.1);
    attacks::with(&own.state.data_store, of_four);

    let mut ship = ShipAttacks::new(&humanity_core::storage::data_dir(), shipped());
    ship.always("hive_drone");
    ship.unwatched();
    let here = [Here { key: "ada".into(), who: 11, eye: point((20.0, 40.0)) + Vec3::Y * humanity_ship::wall_collision::EYE_HEIGHT_M, away: false }];
    ship.step(&here, DT);
    // The same row of the schedule: each has its own times.
    ship.with(|a| (a.ask, a.only) = (Some(Ask::Start), Some("yard_crate".into())));
    ship.step(&here, DT);
    ship.with(of_four);

    // What stands within 25 m of the door, in the mall's own metres.
    let round = |g: &CreatureGround, mall: Vec3| {
        let near = |p: (f32, f32)| (p.0 - way.door.0).hypot(p.1 - way.door.1) < 25.0;
        let cm = |v: f32| (v * 100.0).round() as i32;
        let of = |p: (f32, f32)| (p.0 - mall.x, p.1 - mall.z);
        let mut walls: Vec<[i32; 6]> = g.walls.iter().map(|w| (of(w.a), of(w.b), w.y0 - mall.y, w.y1 - mall.y)).filter(|(a, b, ..)| near(*a) && near(*b)).map(|(a, b, y0, y1)| [cm(a.0), cm(a.1), cm(b.0), cm(b.1), cm(y0), cm(y1)]).collect();
        let mut things: Vec<[i32; 3]> = g.furniture.iter().map(|f| (of(f.centre), f.y0 - mall.y)).filter(|(c, _)| near(*c)).map(|(c, y)| [cm(c.0), cm(c.1), cm(y)]).collect();
        // One that is listed twice stands there once.
        walls.sort();
        walls.dedup();
        things.sort();
        (walls, things)
    };
    let mut seen = [None, None];
    let past = |at: Vec3, mall: Vec3| (at.x - mall.x) < way.door.0;

    let theirs = course(
        &mut ship,
        |s| {
            s.step(&here, DT);
            if let Some(g) = s.ground() {
                seen[0].get_or_insert_with(|| round(g, point((0.0, 0.0))));
            }
            let (shut, at) = s.with(|a| a.now.as_ref().map_or((false, Vec::new()), |n| (!n.forced, n.bodies.iter().filter(|b| b.is == BodyIs::Here).map(|b| Vec3::from_array(b.at)).collect())));
            assert!(!shut || !at.iter().any(|p| past(*p, point((0.0, 0.0)))), "one is in, and the door holds: {at:?}");
        },
        |s, f| s.with(|a| f(a)),
    );
    let mine = course(
        &mut own,
        |s| {
            s.step_for(DT.into());
            let mall = s.state.data_store.get::<AttackGround>(AttackGround::KEY).and_then(|g| g.places.get("mall").copied());
            if let (Some(g), Some(mall)) = (s.state.data_store.get::<CreatureGround>(CreatureGround::KEY), mall) {
                seen[1].get_or_insert_with(|| round(g, mall));
            }
        },
        |s, f| {
            attacks::with(&s.state.data_store, |a| f(a));
        },
    );
    own.finish();

    println!("on a server {theirs:?}\nin your own world {mine:?}");
    let [Some(server), Some(own)] = seen else { panic!("neither walls nor doors were asked for") };
    let only = |a: &Vec<[i32; 6]>, b: &Vec<[i32; 6]>| a.iter().filter(|w| !b.contains(w)).copied().collect::<Vec<_>>();
    println!("{} walls and {} pieces on the server, {} and {} in your own world", server.0.len(), server.1.len(), own.0.len(), own.1.len());
    assert!(server.0.len() > 8 && server.0 == own.0, "walls only the server has: {:?}, only the game: {:?}", only(&server.0, &own.0), only(&own.0, &server.0));
    assert_eq!(server.1, own.1, "the furniture");
    assert_eq!((theirs.1, theirs.2), (mine.1, mine.2), "how it ended, and how many fell");
    let steps = |c: &Course| c.0.iter().map(|(s, _)| *s).collect::<Vec<_>>();
    assert_eq!(steps(&theirs), steps(&mine));
    for ((stage, a), (_, b)) in theirs.0.iter().zip(&mine.0) {
        assert!((a - b).abs() < 2.0 + b * 0.05, "{stage:?}: {a:.1} s on a server, {b:.1} s in your own world");
    }
}

/// EVERYBODY SEES AN ATTACKER WHERE IT IS: somebody with a slow line sees it a little further back on its way than
/// somebody with a quick one, by no more than it goes in the difference between the two, and never anywhere it was not. It
/// goes smoothly on both screens. What that costs is measured and said.
/// RED 2026-12-23 with each drawn 2% out from the corner they are counted from: "1.3889139 m from anywhere it was". And drawn at once,
/// not a moment late, it jumped: 42 m/s on the screen where 7.2 was the most it ran.
#[test]
fn everybody_sees_an_attacker_where_it_is() {
    let far = point((20.0, 40.0));
    let mut s = Server::new(vec![game("ada", 11, far), game("ben", 12, far)]);
    (s.games[0].line_s, s.games[1].line_s) = (0.020, 0.180);
    s.attacked_by(6);
    // Everywhere each has been, by its place among them.
    let mut been: Vec<Vec<Vec3>> = vec![Vec::new(); 6];
    let mut last: [Vec<(usize, hecs::Entity, Vec3)>; 2] = [Vec::new(), Vec::new()];
    let (mut apart, mut off, mut jump, mut frames, mut quickest) = (0.0f32, 0.0f32, 0.0f32, 0, 0.0f32);
    while s.stage() != Some(Stage::Breach) || frames < 300 {
        assert!(s.t < 200.0, "they never come to the door: {:?}", s.stage());
        s.frame();
        for (i, at) in s.has() {
            if been[i].last() != Some(&at) {
                quickest = quickest.max(been[i].last().map_or(0.0, |b| b.distance(at) / DT));
                been[i].push(at);
            }
        }
        let see = [s.games[0].sees(), s.games[1].sees()];
        for ((i, _, a), (j, _, b)) in see[0].iter().zip(&see[1]) {
            assert_eq!(i, j);
            apart = apart.max(a.distance(*b));
        }
        for (all, last) in see.iter().zip(&mut last) {
            for (i, e, at) in all {
                // On the line between two places it was at, one after the other.
                let along = |w: &[Vec3]| {
                    let way = w[1] - w[0];
                    let t = ((*at - w[0]).dot(way) / way.length_squared().max(1e-9)).clamp(0.0, 1.0);
                    (w[0] + way * t).distance(*at)
                };
                off = off.max(been[*i].windows(2).map(along).fold(been[*i][0].distance(*at), f32::min));
                if let Some((_, _, before)) = last.iter().find(|(_, was, _)| was == e) {
                    jump = jump.max(before.distance(*at) * FPS);
                }
            }
            last.clone_from(all);
        }
        frames += (see[0].len() == 6 && see[1].len() == 6) as usize;
    }
    let a_second = s.pictures as f32 / s.t / 2.0;
    println!("{apart:.2} m apart at the most at up to {quickest:.1} m/s, {off:.2} m off the way it went, {jump:.1} m/s on the screen; {a_second:.0} bytes a second for each person");
    let mut took = s.took_ms.clone();
    took.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!("the server's steps, in a test's slow build: {:.2} ms in the middle, and the slowest with when they were: {:.1?}", took[took.len() / 2].0, &took[..4]);
    assert!(quickest > 2.0 && apart > 0.1, "they hardly moved: {quickest} m/s");
    // What arrives waits for the next frame, on either screen.
    assert!(apart < quickest * (0.160 + 2.0 / FPS) + 0.05, "{apart} m apart");
    assert!(off < 0.1, "{off} m from anywhere it was");
    assert!(jump < quickest * 1.5 + 0.5, "it jumps: {jump} m/s on the screen, {quickest} m/s on the ship");
    assert!(a_second < 1000.0, "{a_second} bytes a second");
}

/// THE WATCH ARE WHERE THE SERVER HAS THEM, on both screens: at their posts before it, put there by each game, and in the fight
/// where the server says, a moment late. Both see their blows, both see the same of them on their feet, and once it is over the server has
/// no bodies for them and says no more.
///
/// RED 2026-12-23 with each of: never let go; not sent.
#[test]
fn everybody_sees_the_watch_where_the_server_has_them() {
    let far = point((45.0, 36.0));
    let mut s = Server::watched(vec![game("ada", 11, far), game("ben", 12, far)]);
    (s.games[0].line_s, s.games[1].line_s) = (0.020, 0.180);
    let watch = door().watch.expect("the market has a watch");
    let here = |g: &Game| -> Vec<Vec3> { humanity_systems::attack_watch::seen(&g.world).into_values().map(|at| at + g.home).collect() };
    s.step();
    s.step();
    for g in &s.games {
        let all = here(g);
        assert_eq!(all.len(), watch.posts.len(), "{}", g.key);
        assert!(watch.posts.iter().all(|p| all.iter().any(|at| at.distance(point(*p)) < 0.05)), "{all:?}");
    }
    assert!(s.ship.watch().is_empty(), "nothing is on");
    s.attacked_by(2);
    let (mut off, mut moved, mut seen) = (0.0f32, 0.0f32, 0);
    while s.stage().is_some() {
        assert!(s.t < 400.0, "it never ends: {:?}", s.stage());
        if s.stage() == Some(Stage::Breach) {
            s.ship.with(|a| a.ask = Some(Ask::Next));
        }
        s.frame();
        let theirs = s.ship.watch();
        for g in &s.games {
            for (name, at) in humanity_systems::attack_watch::seen(&g.world) {
                let Some(is) = theirs.get(&name) else { continue };
                off = off.max((at + g.home).distance(*is));
                seen += 1;
            }
        }
        for (at, p) in theirs.values().flat_map(|at| watch.posts.iter().map(move |p| (at, p))).filter(|(at, p)| at.distance(point(**p)) < 9.0) {
            moved = moved.max(at.distance(point(*p)).min(3.0));
        }
    }
    println!("the watch: {off:.2} m from where the server has them at the most, {seen} times looked at");
    // As late as the slower line and the buffer, at a run.
    assert!(seen > 500 && moved > 1.0, "{seen}, {moved}");
    assert!(off < watch.speed_mps * 0.5 + 0.3, "{off} m from where the server has them");
    s.run(1.0);
    assert!(s.ship.watch().len() <= 1, "whoever is hurt may still be on their way");
    for g in &s.games {
        assert!(g.felt(What::Others) > 0, "{} saw no blow", g.key);
        assert_eq!(g.with(|a| a.watch.iter().map(|w| (w.name.clone(), w.stands())).collect::<Vec<_>>()), s.ship.with(|a| a.watch.iter().map(|w| (w.name.clone(), w.stands())).collect::<Vec<_>>()));
        assert_eq!(g.world.query::<(&humanity_systems::attack_watch::OnWatch, &crate::net::sync::SnapshotBuffer)>().iter().count(), 0, "they are left to themselves");
    }
}

/// A FIGHT ON A SERVER: Ben, whose line takes 180 ms, stands in their way and strikes, and Ada watches from the end of
/// the yard. What he strikes loses its health in both games and falls in both. What they do to him comes out of his health
/// alone, by as much as the server said. Ada sees the blows, and he alone has what they carried, and the thanks.
/// RED 2026-12-23 with every blow taken for your own: Ada, who only watched, had what they carried too.
#[test]
fn a_fight_on_a_server_is_the_same_for_everybody() {
    let way = door();
    let stands = (way.outside.0, way.outside.1 - 4.0);
    let mut s = Server::new(vec![game("ada", 11, point((67.0, 53.0))), game("ben", 12, point(stands))]);
    (s.games[0].line_s, s.games[1].line_s) = (0.020, 0.180);
    s.attacked_by(2);
    let mut ready_s = 0.0;
    let mut half_dead = false;
    while s.stage().is_some() {
        assert!(s.t < 300.0, "it never ends: {:?}, {:?} landed", s.stage(), s.landed);
        s.frame();
        let t = s.t;
        let ben = &mut s.games[1];
        if t >= ready_s && ben.sees().iter().any(|(_, _, at)| at.distance(ben.at) < 2.2) {
            ben.strikes(t);
            ready_s = t + combat::SWING_S;
        }
        // Both have the same health for it, to a hundredth, once both have heard.
        if !half_dead && s.landed.0 == 2 {
            (0..30).for_each(|_| s.frame());
            let of = |g: &Game| g.sees().iter().map(|(_, e, _)| (g.world.get::<&Health>(*e).unwrap().current).round() as i32).collect::<Vec<_>>();
            assert_eq!(of(&s.games[0]), of(&s.games[1]));
            assert!(of(&s.games[0]).iter().sum::<i32>() < 90 - 20, "{:?}", of(&s.games[0]));
            half_dead = true;
        }
    }
    s.run(1.0);
    println!("{:?} landed and did not; Ben has {:.1} left and was told he lost {:?}", s.landed, s.games[1].health(), s.lost);
    assert!(half_dead && s.landed.0 >= 8 && s.landed.1 <= 1, "{:?} landed and did not", s.landed);
    assert_eq!(s.ship.with(|a| a.last), Some(attacks::Outcome::Held));
    for g in &s.games {
        let fell = g.world.query::<(&Dead, &humanity_core::ecs::components::Creature)>().iter().count();
        assert_eq!((fell, g.sees().len(), g.felt(What::Died)), (2, 0, 2), "{}: how many lie there, are up, and were seen to fall", g.key);
    }
    let [ada, ben] = &s.games[..] else { unreachable!() };
    assert!(ben.health() < 95.0 && (100.0 - ben.health() - s.lost["ben"]).abs() < 0.01, "{} left, and told {:?}", ben.health(), s.lost);
    assert!(ada.health() == 100.0 && s.lost.len() == 1);
    assert!(ben.felt(What::Taken) > 0 && ben.felt(What::Given) == s.landed.0 + s.landed.1 && ben.felt(What::Others) == 0, "{} taken, {} given, {} of others", ben.felt(What::Taken), ben.felt(What::Given), ben.felt(What::Others));
    assert!(ada.felt(What::Others) >= s.landed.0 && ada.felt(What::Taken) + ada.felt(What::Given) == 0, "{} of others", ada.felt(What::Others));
    assert!(ben.loot > 0 && ada.loot == 0);
    let thanked = |g: &Game| g.said.iter().any(|l| l.contains("stopped"));
    assert!(thanked(ben) && !thanked(ada), "{:?} {:?}", ben.said, ada.said);
}

/// ON A PEACEFUL SERVER THE SAME FIGHT HURTS NOBODY: Ben stands in their way and strikes, with a line of 180 ms. He feels
/// their blows and loses no health; when he has taken as many as would have killed him, his server has them leave him
/// alone, and tells him alone. Those he struck enough walk home alive in both games, and nothing is dropped.
#[test]
fn a_fight_on_a_peaceful_server_hurts_nobody() {
    let way = door();
    let mut s = Server::new(vec![game("ada", 11, point((67.0, 53.0))), game("ben", 12, point((way.outside.0, way.outside.1 - 4.0)))]);
    s.ship.play_by(&Default::default());
    for g in &mut s.games {
        g.data.insert(humanity_systems::harm::KEY, Harm::Peaceful);
    }
    (s.games[0].line_s, s.games[1].line_s) = (0.020, 0.180);
    s.attacked_by(4);
    let (mut ready_s, mut most, mut rested) = (0.0, 0.0f32, false);
    while s.stage().is_some() {
        assert!(s.t < 400.0, "it never ends: {:?}, {:?} landed", s.stage(), s.landed);
        s.frame();
        let t = s.t;
        let ben = &mut s.games[1];
        let (out_s, taken) = ben.with(|a| (a.part(ME).out_s, a.part(ME).taken));
        most = most.max(taken);
        rested |= out_s > 0.0;
        // He only stands there until he has had to rest once.
        if rested && out_s <= 0.0 && t >= ready_s && ben.sees().iter().any(|(_, _, at)| at.distance(ben.at) < 2.2) {
            ben.strikes(t);
            ready_s = t + combat::SWING_S;
        }
        assert!(s.games.iter().all(|g| g.health() == 100.0));
    }
    s.run(1.0);
    let lost = s.lost["ben"];
    println!("{:?} landed and did not; Ben took {lost:.0} and lost nothing", s.landed);
    assert!(rested && most > 0.7 && lost >= 100.0 && s.landed.0 >= 8, "rested {rested}, {most} of it, {lost} taken, {:?} landed", s.landed);
    for g in &s.games {
        let fell = g.world.query::<&Dead>().iter().count();
        assert_eq!((fell, g.sees().len(), g.felt(What::Died), g.loot), (0, 0, 0, 0), "{}: dead, about, seen to fall, dropped", g.key);
    }
    let rests = |g: &Game| g.said.iter().any(|l| l.contains("rest for 30 seconds"));
    assert!(rests(&s.games[1]) && !rests(&s.games[0]), "{:?} {:?}", s.games[1].said, s.games[0].said);
}

/// THEY LEAVE THE DEAD ALONE: somebody who has died is struck no more until they are up again.
/// RED 2026-12-23 with whoever is down struck like anybody else: 108 lost, where 20 had been when she died.
#[test]
fn nobody_goes_for_somebody_who_has_died() {
    let way = door();
    let mut s = Server::new(vec![game("ada", 11, point((way.outside.0, way.outside.1 - 4.0)))]);
    s.attacked_by(2);
    let lost = |s: &Server| s.lost.get("ada").copied().unwrap_or(0.0);
    while lost(&s) < 20.0 {
        assert!(s.t < 120.0, "nobody struck her: {:?}", s.has());
        s.step();
    }
    s.ship.down("ada", true);
    s.run(0.3);
    let so_far = lost(&s);
    s.run(10.0);
    assert_eq!(lost(&s), so_far, "she is dead");
    assert!(s.stage() == Some(Stage::Breach) || s.stage() == Some(Stage::Approach), "they go on with what they came for: {:?}", s.stage());
    s.ship.down("ada", false);
    s.run(10.0);
    assert!(lost(&s) > so_far, "and up again");
}

/// ONE PERSON STRIKES ANOTHER ON A SERVER, with no attack anywhere: Ada strikes Ben three times with an axe, and Cyn watches.
/// In Combat each takes 14 from Ben alone, opens a wound, and is felt once by each of them. On a Peaceful server the same
/// three land and are seen by Ada and Cyn, and Ben loses nothing and has nothing on his screen. A fourth that comes too
/// soon after the third is nothing to anybody.
///
/// RED 2026-12-23 with each of: the server tells nobody; others are not seen; what takes nothing is felt.
#[test]
fn a_blow_between_people_lands_once_in_each_game() {
    for harm in [Harm::Combat, Harm::Peaceful] {
        let at = [(50.0, 30.0), (51.5, 30.0), (56.0, 34.0)].map(point);
        let mut s = Server::new(vec![game("ada", 11, at[0]), game("ben", 12, at[1]), game("cyn", 13, at[2])]);
        if harm == Harm::Peaceful {
            s.ship.play_by(&Default::default());
        }
        for i in 0..3 {
            s.games[i].data.insert(humanity_systems::harm::KEY, harm);
            s.games[i].line_s = 0.020 + 0.080 * i as f32;
            for (j, name) in ["Ada", "Ben", "Cyn"].into_iter().enumerate().filter(|(j, _)| *j != i) {
                s.games[i].meets(11 + j as u64, name, at[j]);
            }
        }
        s.run(11.0);
        assert_eq!(s.stage(), None);
        for wait in [1.0, 1.0, 0.3, 1.0] {
            let t = s.t;
            s.games[0].strikes_person(12, t);
            (0..(wait * FPS) as usize).for_each(|_| s.frame());
        }
        assert_eq!(s.landed, (3, 1), "{harm:?}: landed, and did not");
        let [ada, ben, cyn] = &s.games[..] else { unreachable!() };
        let left = if harm == Harm::Combat { 100.0 - 3.0 * 14.0 } else { 100.0 };
        assert_eq!((ada.health(), ben.health().round(), cyn.health()), (100.0, left, 100.0), "{harm:?}");
        let wounds = ben.world.get::<&humanity_systems::wounds::Injuries>(ben.me).map_or(0, |i| i.pending.len());
        let hurt = if harm == Harm::Combat { 3 } else { 0 };
        assert_eq!((wounds, ben.felt.len(), ben.felt(What::Taken)), (hurt, hurt, hurt), "{harm:?}: {:?}", ben.felt);
        assert_eq!((ada.felt(What::Given), cyn.felt(What::Others)), (4, 3), "{harm:?}: what Ada felt of her own, and Cyn saw");
        assert_eq!((ada.felt.len(), cyn.felt.len()), (4, 3));
    }
}

/// THE GUN IN ADA'S HANDS HITS BEN, who stands in the way: he alone loses health, he is told whose it was, and it hits nobody
/// behind him. On a Peaceful server he loses nothing.
///
/// RED 2026-12-23 with each of: the gun sees no walls yet; a shot hurts in peaceful.
#[test]
fn a_gun_on_a_server_hits_a_friend_in_its_way() {
    let guns = Guns::from_ron(&std::fs::read(humanity_core::storage::data_dir().join(attack_guns::FILE)).unwrap()).unwrap();
    let gun = guns.over(&door().id).next().expect("the yard's gun").clone();
    for harm in [Harm::Combat, Harm::Peaceful] {
        let stands = point((65.0, 30.0));
        let mut s = Server::new(vec![game("ada", 11, point(gun.stand)), game("ben", 12, stands)]);
        if harm == Harm::Peaceful {
            s.ship.play_by(&Default::default());
        }
        for g in &mut s.games {
            g.data.insert(humanity_systems::harm::KEY, harm);
        }
        s.games[0].meets(12, "Ben", stands);
        s.games[1].meets(11, "Ada", point(gun.stand));
        s.run(11.0);
        s.attacked_by(2);
        s.ship.with(|a| a.now.as_mut().unwrap().left_s = 60.0);
        assert!(s.press(0, Target::Gun(gun.id.clone())));
        s.run(10.0);
        let mount = point((0.0, 0.0)) + Vec3::new(gun.at.0, gun.at.1, gun.at.2);
        let (yaw, pitch) = attack_guns::toward(mount, stands + Vec3::Y);
        for _ in 0..80 {
            let hand = serde_json::from_value(aim_message(Some((&gun.id, Hand { who: ME, yaw, pitch, fire: true })))).unwrap();
            s.ship.aim("ada", Some(hand));
            s.step();
        }
        let shot = s.ship.with(|a| a.now.as_ref().and_then(|n| n.guns.get(&gun.id)).map(|g| (g.fired, g.hits))).unwrap();
        let [ada, ben] = &s.games[..] else { unreachable!() };
        assert!(shot.0 >= 6 && shot.1 == 0, "{shot:?}");
        assert_eq!((ben.health() < 90.0, ada.health()), (harm == Harm::Combat, 100.0), "{harm:?}: {} left", ben.health());
        assert_eq!(ben.felt(What::Taken) > 2, harm == Harm::Combat, "{harm:?}");
        assert_eq!(ben.health() == 100.0, harm == Harm::Peaceful);
    }
}

/// A SPECIES MADE FROM PARTS IS THE SAME ONE IN EVERY GAME, with the health and the name it has on the server, though a
/// game has other parts than the server, and for somebody who joins when they are already out.
/// RED 2026-12-23: with the species left out of its word, ada had None.
#[test]
fn a_species_on_a_server_is_the_same_in_every_game() {
    use humanity_core::ecs::components::Name;
    use humanity_systems::species;
    let stands = point((67.0, 53.0));
    let mut s = Server::as_shipped(vec![game("ada", 11, stands), game("ben", 12, stands), game("cleo", 13, stands)]);
    s.games[1].data.remove(species::KEY);
    s.attacked_by(2);
    while s.has().len() < 2 {
        assert!(s.t < 30.0, "they never come out");
        s.frame();
    }
    // Cleo has been told nothing yet.
    s.games[2].with(|a| *a = Default::default());
    s.welcome(2);
    (0..60).for_each(|_| s.frame());
    let kind = s.ship.with(|a| a.now.as_ref().unwrap().kind.clone()).expect("it is of a species");
    for g in &s.games {
        assert_eq!(g.with(|a| a.now.as_ref().unwrap().kind.clone()).as_ref(), Some(&kind), "{}", g.key);
        let sees: Vec<(f32, String)> = g.sees().iter().map(|(_, e, _)| (g.world.get::<&Health>(*e).unwrap().max, g.world.get::<&Name>(*e).unwrap().0.clone())).collect();
        // The first of them is the one that leads, where their kind has one.
        let first = kind.led_by().unwrap_or_else(|| kind.clone());
        assert_eq!(sees, [first.health, kind.health].map(|h| (h, kind.name(None))), "{}", g.key);
    }
    // Told whole when it goes into another step, not every second.
    assert!(s.biggest < 4500, "{} bytes the longest word", s.biggest);
}

/// THE YARD'S GUN BY HAND, ON A SERVER: Ada aims it, and it turns, fires and strikes for everybody as she would have it.
/// Ben, who takes hold of it after her, does not have it until she lets go. She is thanked for whom it brought down.
/// RED 2026-12-23 with a gun that anybody can take: "left: Some(11) right: Some(12)", hers while he had hold of it.
#[test]
fn a_gun_on_a_server_is_aimed_by_whoever_has_it() {
    let guns = Guns::from_ron(&std::fs::read(humanity_core::storage::data_dir().join(attack_guns::FILE)).unwrap()).unwrap();
    let gun = guns.over(&door().id).next().expect("the yard's gun").clone();
    let mut s = Server::new(vec![game("ada", 11, point(gun.stand)), game("ben", 12, point(gun.stand))]);
    (s.games[0].line_s, s.games[1].line_s) = (0.020, 0.040);
    s.attacked_by(2);
    s.ship.with(|a| a.now.as_mut().unwrap().left_s = 30.0);
    s.step();
    assert!(s.press(0, Target::Gun(gun.id.clone())));
    s.run(10.0);
    s.ship.with(|a| a.now.as_mut().unwrap().left_s = 0.3);
    let mount = point((0.0, 0.0)) + Vec3::new(gun.at.0, gun.at.1, gun.at.2);
    let of = |g: &Game| g.with(|a| a.now.as_ref().and_then(|n| n.guns.get(&gun.id).map(|g| (g.yaw, g.pitch, g.fired, g.manned))));
    let away = gun.within((attack_guns::toward(mount, point((gun.rests_on.0, gun.rests_on.2))).0 + 1.2, 0.0));
    let (mut bens, mut shot) = (0, (0, 0));
    while s.stage().is_some_and(|st| st != Stage::Retreat) && s.has().len() + usize::from(s.stage() == Some(Stage::Warning)) > 0 {
        assert!(s.t < 200.0, "it never ends: {:?}", s.stage());
        s.frame();
        shot = s.ship.with(|a| a.now.as_ref().and_then(|n| n.guns.get(&gun.id)).map_or(shot, |g| (g.fired, g.hits)));
        if s.frames % 3 != 0 {
            continue;
        }
        let t = s.t;
        // Ada at the nearest she sees; Ben to one side, from the moment there is something to see.
        let near = s.games[0].sees().into_iter().map(|(_, _, at)| at + Vec3::Y * 0.3).min_by(|a, b| a.distance(mount).total_cmp(&b.distance(mount)));
        let Some(at) = near else { continue };
        let (yaw, pitch) = attack_guns::toward(mount, at);
        let ada = Hand { who: ME, yaw, pitch, fire: true };
        let ben = Hand { who: ME, yaw: away.0, pitch: away.1, fire: true };
        for (g, hand, from) in [(0, ada, 0), (1, ben, 60)] {
            bens += 1;
            if bens > from {
                let line = s.games[g].line_s;
                s.games[g].up.push_back((t + line, aim_message(Some((&gun.id, hand)))));
            }
        }
        // Both games have it as the server does, near enough: never to the side Ben wants.
        for g in &s.games {
            if let Some((yaw, _, fired, manned)) = of(g).filter(|_| bens > 120) {
                assert!((yaw - away.0).abs() > 0.3 && manned == Some(11) && fired > 0, "{}: {yaw}, {fired} rounds, {manned:?}", g.key);
            }
        }
    }
    println!("{} rounds, {} hits, in {:.0} s", shot.0, shot.1, s.t);
    assert!(shot.1 > 0, "she hits nobody");
    while s.stage().is_some() {
        assert!(s.t < 400.0, "it never ends");
        s.step();
    }
    s.run(0.5);
    let thanked = |g: &Game| g.said.iter().any(|l| l.contains("stopped"));
    assert!(thanked(&s.games[0]) && !thanked(&s.games[1]), "{:?} {:?}", s.games[0].said, s.games[1].said);
    // Whoever comes after has it once it is let go of.
    s.ship.with(|a| *a = Default::default());
    s.attacked_by(2);
    s.ship.with(|a| a.now.as_mut().unwrap().left_s = 60.0);
    assert!(s.press(0, Target::Gun(gun.id.clone())));
    s.run(8.0);
    let hold = |s: &mut Server, who: &str, on: bool| s.ship.aim(who, on.then(|| serde_json::from_value(aim_message(Some((&gun.id, Hand::default())))).unwrap()));
    let has = |s: &Server| of(&s.games[0]).and_then(|g| g.3);
    // Ben first this time: the server goes through people by their keys, and hers comes before his.
    hold(&mut s, "ben", true);
    s.step();
    hold(&mut s, "ada", true);
    s.run(0.3);
    assert_eq!(has(&s), Some(12));
    hold(&mut s, "ben", false);
    s.run(0.3);
    assert_eq!(has(&s), Some(11), "he let go");
    s.run(2.0);
    assert_eq!(has(&s), None, "nobody has said anything for a while");
}
