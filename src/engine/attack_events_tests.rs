//! One attack for everybody on a server (alien invasions rung 5a, docs/design/alien-invasions.md, section 10):
//! the server's own `ShipAttacks`, and games that hear nothing but what it sends.

use super::*;
use crate::relay::handlers::attacks::{Here, ShipAttacks};
use glam::Vec3;
use humanity_core::ecs::systems::System;
use humanity_systems::attack_jobs::{self as jobs, Jobs};
use humanity_systems::attacks::{Ask, AttackGround, AttackSystem, Runs, Stage, Way, Ways, ME, WAYS_KEY};
use humanity_systems::notices;

const DT: f32 = 0.1;
/// Where the mall stands in the ship's metres.
const MALL: Vec3 = Vec3::new(300.0, 0.0, -120.0);

/// A person and their game, whose home's metres begin somewhere of its own.
struct Game {
    key: &'static str,
    who: u64,
    /// Their feet, in the ship's metres.
    at: Vec3,
    data: DataStore,
    system: AttackSystem,
    world: hecs::World,
    said: Vec<String>,
}

fn mall(id: &str) -> Option<Vec3> {
    (id == "mall").then_some(MALL)
}

fn game(key: &'static str, who: u64, at: Vec3) -> Game {
    let mut data = DataStore::new();
    let dir = humanity_core::storage::data_dir();
    attacks::load(&mut data, &dir);
    let creatures = humanity_systems::livestock::CreatureRegistry::from_csv(&std::fs::read(dir.join("creatures.csv")).unwrap()).unwrap();
    data.insert("creature_registry", creatures);
    notices::register(&mut data);
    attacks::register(&mut data);
    let home = Vec3::new(who as f32 * 1000.0, 3.0, 0.0);
    let places = attack_told::places(data.get::<Ways>(WAYS_KEY).unwrap(), |id| Some(mall(id)? - home));
    data.insert(AttackGround::KEY, AttackGround { runs: Runs::Told, people: vec![(ME, at - home)], places, ..Default::default() });
    Game { key, who, at, data, system: AttackSystem::default(), world: hecs::World::new(), said: Vec::new() }
}

impl Game {
    fn with<R>(&self, f: impl FnOnce(&mut attacks::Attacks) -> R) -> R {
        attacks::with(&self.data, f).unwrap()
    }

    fn tick(&mut self) {
        self.system.tick(&mut self.world, DT, &self.data);
        self.said.extend(notices::take_said(&self.data));
    }
}

/// A server and the games on it.
struct Server {
    ship: ShipAttacks,
    games: Vec<Game>,
    /// Bytes sent to each person so far, and how many seconds have gone by.
    bytes: usize,
    biggest: usize,
    t: f32,
}

impl Server {
    fn new(games: Vec<Game>) -> Server {
        let mut s = Server { ship: ShipAttacks::new(&humanity_core::storage::data_dir(), mall), games, bytes: 0, biggest: 0, t: 0.0 };
        for i in 0..s.games.len() {
            s.welcome(i);
        }
        s
    }

    fn welcome(&mut self, i: usize) {
        on_welcome(&self.games[i].data, &json!({ "type": "game_welcome", "attack": self.ship.welcome() }));
    }

    /// A step of the server, what it says to whoever it is for, and a step of every game.
    fn step(&mut self) {
        let here: Vec<Here> = self.games.iter().map(|g| Here { key: g.key.into(), who: g.who, eye: g.at + Vec3::Y * humanity_ship::wall_collision::EYE_HEIGHT_M }).collect();
        for w in self.ship.step(&here, DT) {
            let text = w.message.to_string();
            self.biggest = self.biggest.max(text.len());
            self.bytes += text.len() * if w.to.is_none() { self.games.len() } else { 1 };
            let read: Value = serde_json::from_str(&text).unwrap();
            for g in self.games.iter().filter(|g| w.to.as_deref().is_none_or(|to| to == g.key)) {
                assert!(on_game_message(&g.data, &read, true));
            }
        }
        self.games.iter_mut().for_each(Game::tick);
        self.t += DT;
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

fn point(p: (f32, f32)) -> Vec3 {
    MALL + Vec3::new(p.0, 0.0, p.1)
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
    s.ship.with(|a| a.ask = Some(Ask::Drill));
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
    s.ship.with(|a| a.ask = Some(Ask::Drill));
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
}
