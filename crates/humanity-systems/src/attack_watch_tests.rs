//! The crew who stand watch behind a door (`attack_watch`), in the attacks' own test yard: two of them, in the shop behind the door
//! that is broken.

use super::*;
use crate::ai::Raider;
use crate::attack_told::{Told, Worth};
use crate::attack_watch::{standing, Away, Guard, OnWatch, Watch};
use crate::combat::CombatSystem;
use humanity_core::ecs::components::{AIBehavior, Faction, Name};

const POSTS: [(f32, f32); 2] = [(6.0, 8.0), (9.0, 8.0)];

fn watch() -> Watch {
    Watch { posts: POSTS.to_vec(), health: 100.0, speed_mps: 3.6, blow: 9.0, every_s: 1.2, notice_m: 12.0, braces: 1, back_h: 1.0 }
}

/// A yard with a watch in its shop, where blows land.
struct Yard {
    s: Scene,
    combat: CombatSystem,
}

impl Yard {
    fn with(w: Option<Watch>) -> Yard {
        let s = made();
        let mut all = ways(60.0);
        all.ways[0].watch = w;
        let mut y = Yard { s, combat: CombatSystem::new() };
        y.s.data.insert(WAYS_KEY, all);
        y.tick();
        y
    }

    fn tick(&mut self) {
        self.s.tick();
        self.combat.tick(&mut self.s.world, DT, &self.s.data);
    }

    fn run(&mut self, seconds: f32) {
        (0..(seconds / DT) as usize).for_each(|_| self.tick());
    }

    fn until(&mut self, most_s: f32, is: impl Fn(&Yard) -> bool) {
        let mut t = 0.0;
        while !is(self) {
            assert!(t < most_s, "not after {most_s} s: {:?}", self.s.now(|a| a.clone()));
            self.tick();
            t += DT;
        }
    }

    /// `n` of a kind that `is`, warned of at the shop.
    fn warned(&mut self, n: u32, is: impl Fn(&mut Sheet)) {
        let mut kind = one_that(&self.s, |k| k.part("skin") == Some("bare") && k.part("mind") == Some("keen"));
        is(&mut kind);
        self.s.start();
        self.s.now(|a| {
            let now = a.now.as_mut().unwrap();
            (now.kind, now.count) = (Some(kind), n);
        });
    }

    fn all(&self) -> Vec<Guard> {
        self.s.now(|a| a.watch.clone())
    }

    /// Those in the world: where, on whose side, and whether the behaviour system walks them.
    fn seen(&self) -> Vec<(Vec3, Option<String>, bool)> {
        self.s.world.query::<(&Transform, &OnWatch, Option<&Faction>, Option<&AIBehavior>)>().iter().map(|(t, _, f, ai)| (t.position, f.map(|f| f.id.clone()), ai.is_some())).collect()
    }

    /// One of them can take no more.
    fn done_for(&mut self, i: usize) {
        let e = self.all()[i].entity.expect("in the world");
        self.s.world.get::<&mut Health>(e).unwrap().current = 0.0;
        self.tick();
    }

    fn person_at(&mut self, at: Vec3) {
        self.s.data.insert(PLAYER_FEET_KEY, at);
        self.s.ground(|g| g.people = vec![(ME, at)]);
    }
}

fn post(i: usize) -> Vec3 {
    Vec3::new(POSTS[i].0, 0.0, POSTS[i].1)
}

/// THEY ARE THERE FOR WHOEVER IS NEAR, and a number for everybody else: at their posts, facing the door, with nothing for the
/// behaviour system to do. Each is one of the crew, and nobody stands at two posts.
///
/// RED 2026-12-23 with each of: always there; looking the other way; one person at two posts.
#[test]
fn they_stand_at_their_posts_for_whoever_is_near() {
    let mut y = Yard::with(Some(watch()));
    assert_eq!((y.seen().len(), standing(&y.all(), "shop")), (0, (2, 2)), "nobody is near");
    y.person_at(Vec3::new(5.0, 0.0, 40.0));
    y.run(0.5);
    let seen = y.seen();
    assert_eq!(seen.len(), 2);
    for i in 0..2 {
        assert!(seen.iter().any(|(at, side, walks)| at.distance(post(i)) < 0.01 && side.is_none() && !walks), "{seen:?}");
    }
    for (t, _) in y.s.world.query::<(&Transform, &OnWatch)>().iter() {
        let to = Vec3::new(7.5, 0.0, WALL_Z) - t.position;
        assert!((t.rotation * Vec3::Z).dot(to.normalize()) > 0.99, "one looks away from the door");
    }
    let names: Vec<String> = y.all().into_iter().map(|g| g.name).collect();
    assert!(names[0] != names[1] && names.iter().all(|n| ["Ada", "Ben", "Cho", "Dov", "Eve"].contains(&n.as_str())), "{names:?}");
    y.person_at(FAR);
    y.run(0.1);
    assert_eq!(y.seen().len(), 0);
}

/// THEY FIGHT WHATEVER GETS IN, with nobody else there: what broke the door is struck down and takes nothing, where with no watch it
/// has what it came for. That was not the person's doing, and nobody thanks them for it.
///
/// RED 2026-12-23 with each of: they only watch; thanked for nothing.
#[test]
fn they_fight_whatever_gets_in() {
    for on in [true, false] {
        let mut y = Yard::with(on.then(watch));
        let credits = y.s.credits();
        y.warned(1, |k| (k.health, k.stays) = (60.0, false));
        y.until(240.0, |y| y.s.stage().is_none());
        let last = y.s.now(|a| a.last);
        assert_eq!(last, Some(if on { Outcome::Stopped } else { Outcome::Took }));
        assert_eq!(y.s.credits(), credits, "nobody thanks whoever was not there");
        y.tick();
        assert!(y.all().iter().all(|g| g.stands() && g.health == 100.0), "whoever is still on their feet is seen to: {:?}", y.all());
    }
}

/// THEY STAY IN THEIR ROOM: while the attackers are at the door, and after they have gone out again, nobody runs after them, though both
/// are still on their feet.
///
/// RED 2026-12-23 with out after them.
#[test]
fn they_do_not_go_out_after_anybody() {
    let mut y = Yard::with(Some(Watch { health: 1.0e6, ..watch() }));
    y.warned(1, |k| k.health = 5000.0);
    y.until(240.0, |y| {
        assert!(y.seen().iter().all(|(at, ..)| at.z > WALL_Z - 0.6), "{:?}", y.seen());
        y.s.stage().is_none()
    });
    assert_eq!((y.s.now(|a| a.last.is_some()), standing(&y.all(), "shop")), (true, (2, 2)));
}

/// ONE WHO CAN FIGHT NO MORE WALKS OUT TO THE SEATS, and nobody goes for them on the way. They are one of the hurt there until they are
/// well, and then they are at their post again.
///
/// RED 2026-12-23 with each of: still in the fight; on the seat at once; never well.
#[test]
fn whoever_is_hurt_walks_to_the_seats_and_is_back_when_they_are_well() {
    let mut y = Yard::with(Some(watch()));
    y.warned(1, |k| k.health = 5000.0);
    y.until(60.0, |y| y.s.stage() == Some(Stage::Approach));
    y.tick();
    let who = y.all()[0].name.clone();
    y.done_for(0);
    assert!(matches!(y.all()[0].away, Away::Going(_)), "{:?}", y.all());
    y.tick();
    let going = |y: &Yard| y.s.world.query::<(&OnWatch, &Transform, Option<&Faction>)>().iter().find(|(on, ..)| on.goes).map(|(_, t, f)| (t.position, f.is_none()));
    assert_eq!(going(&y).map(|(_, alone)| alone), Some(true), "nobody goes for them");
    assert_eq!((y.s.hurt().len(), standing(&y.all(), "shop")), (0, (1, 2)), "not on the seat before they are there");
    y.until(30.0, |y| y.all()[0].away == Away::Hurt);
    assert_eq!(y.s.hurt().iter().map(|h| h.name.clone()).collect::<Vec<_>>(), [who]);
    assert!(going(&y).is_none(), "one person, in one place");
    y.s.now(|a| a.ask = Some(Ask::Stop));
    y.tick();
    y.s.play_h(3.0);
    assert_eq!((y.s.hurt().len(), standing(&y.all(), "shop")), (0, (2, 2)));
    assert_eq!(y.all()[0].health, 100.0);
}

/// WHERE EVERY SEAT IS TAKEN they are seen to elsewhere, and are back after a while all the same.
///
/// RED 2026-12-23 with gone for good.
#[test]
fn with_every_seat_taken_they_are_back_after_a_while() {
    let mut y = Yard::with(Some(Watch { back_h: 0.5, ..watch() }));
    let mut all = y.s.data.get::<Ways>(WAYS_KEY).unwrap().clone();
    all.ways[0].seats.clear();
    y.s.data.insert(WAYS_KEY, all);
    y.warned(1, |k| k.health = 5000.0);
    y.until(60.0, |y| y.s.stage() == Some(Stage::Approach));
    y.tick();
    y.done_for(1);
    y.until(60.0, |y| matches!(y.all()[1].away, Away::For(_)));
    assert!(y.s.hurt().is_empty());
    y.s.now(|a| a.ask = Some(Ask::Stop));
    y.tick();
    y.s.play_h(0.4);
    assert_eq!(standing(&y.all(), "shop"), (1, 2));
    y.s.play_h(0.2);
    assert_eq!(standing(&y.all(), "shop"), (2, 2));
}

/// A DRILL IS FOR WHOEVER PLAYS IT: the watch stay where they are, nobody goes for them, and no more come because of them.
///
/// RED 2026-12-23 with each of: in a drill too; they join the drill.
#[test]
fn a_drill_leaves_them_where_they_are() {
    let come = |w: Option<Watch>, ask: Ask| {
        let mut y = Yard::with(w);
        y.s.now(|a| a.ask = Some(ask));
        y.tick();
        let n = y.s.now(|a| a.now.as_ref().map(|n| n.count)).expect("one is on");
        (y, n)
    };
    let strong = || Some(Watch { health: 9000.0, ..watch() });
    let (mut y, with) = come(strong(), Ask::Drill(Some(Practice::Attack)));
    assert_eq!(with, come(None, Ask::Drill(Some(Practice::Attack))).1);
    y.tick();
    y.until(240.0, |y| {
        let seen = y.seen();
        assert!(y.s.stage().is_none() || seen.len() == 2 && seen.iter().all(|(at, side, _)| side.is_none() && (0..2).any(|i| at.distance(post(i)) < 0.01)), "{seen:?}");
        y.s.stage().is_none()
    });
    assert!(y.s.world.query::<&Raider>().iter().next().is_none() && standing(&y.all(), "shop") == (2, 2));
}

/// THEY COUNT WHEN IT IS SAID HOW MANY COME, as many as stand there then, and they have set their brace when the attackers come out.
///
/// RED 2026-12-23 with each of: nobody counts them; no brace; the hurt count too.
#[test]
fn they_count_and_they_brace_the_door() {
    let begun = |w: Option<Watch>, away: Away| {
        let mut y = Yard::with(w);
        // A person of no account, so that it is the watch that counts.
        y.s.world.query_mut::<(&mut Health, &Controllable)>().into_iter().for_each(|(h, _)| h.current = 1.0);
        y.s.now(|a| a.watch.iter_mut().for_each(|g| g.away = away));
        y.s.start();
        let n = y.s.now(|a| a.now.as_ref().unwrap().count);
        y.until(60.0, |y| y.s.stage() == Some(Stage::Approach));
        (n, y.s.now(|a| a.now.as_ref().unwrap().braced))
    };
    let strong = || Some(Watch { health: 2000.0, blow: 40.0, ..watch() });
    let (alone, watched, hurt) = (begun(None, Away::No), begun(strong(), Away::No), begun(strong(), Away::For(1e6)));
    assert!(watched.0 > alone.0, "{watched:?} against {alone:?}");
    assert_eq!((alone.1, watched.1), (0.0, 120.0), "one brace");
    assert_eq!(hurt, alone, "whoever is hurt counts for nothing");
}

/// A ROOM WITH ONE OF THEM ON THEIR FEET IN IT IS NOT LOST; once they are all out of it, it is.
#[test]
fn a_room_with_one_of_them_in_it_is_not_lost() {
    for strong in [true, false] {
        let mut y = Yard::with(Some(watch()));
        let mut all = y.s.data.get::<Ways>(WAYS_KEY).unwrap().clone();
        all.ways[0].section = Some(held::section());
        all.ways[0].watch = Some(Watch { health: if strong { 1e6 } else { 1.0 }, blow: 0.1, ..watch() });
        y.s.data.insert(WAYS_KEY, all);
        y.s.now(|a| a.watch.clear());
        y.warned(2, |k| (k.stays, k.health) = (true, 5000.0));
        y.until(400.0, |y| y.s.stage().is_none() || y.s.stage() == Some(Stage::Held));
        let lost = y.s.stage() == Some(Stage::Held);
        assert_eq!(lost, !strong);
        if lost {
            assert!(y.seen().is_empty() && standing(&y.all(), "shop").0 == 0, "{:?}", y.all());
        }
    }
}

/// WHAT WAS SAVED GOES ON: who is hurt stays hurt and who stands stands, each in their own body again.
/// RED 2026-12-23 with whoever has no body taken for one who is at the seats: they sat there as soon as the game was opened.
#[test]
fn a_save_keeps_who_stands_and_who_is_away() {
    let mut y = Yard::with(Some(watch()));
    y.warned(1, |k| k.health = 5000.0);
    y.until(60.0, |y| y.s.stage() == Some(Stage::Approach));
    y.tick();
    y.done_for(0);
    let saved = serde_json::to_string(&y.s.now(|a| a.clone())).unwrap();
    let back: Attacks = serde_json::from_str(&saved).unwrap();
    let mut other = Yard::with(Some(watch()));
    other.s.now(|a| *a = back);
    other.tick();
    other.tick();
    assert!(matches!(other.all()[0].away, Away::Going(_)) && other.all()[1].stands());
    assert_eq!(other.seen().len(), 2);
}

/// A SERVER SAYS WHO STANDS, at once when that changes and not for every blow; and a game that has its word puts them at their posts
/// by itself for whoever is near. The server has no bodies for them while nothing is on.
///
/// RED 2026-12-23 with each of: said for every blow; a new body at every word.
#[test]
fn a_server_says_who_stands_and_a_game_puts_them_there() {
    let mut server = Yard::with(Some(watch()));
    server.s.ground(|g| (g.runs, g.people) = (Runs::ForAll, vec![(3, post(0))]));
    server.run(0.5);
    assert!(server.seen().is_empty(), "nothing is on");
    server.s.now(|a| a.watch[1].away = Away::Hurt);
    let told = |y: &Yard| y.s.now(|a| Told::of(a));
    let now = told(&server);
    assert_eq!(now.watch.iter().map(Guard::stands).collect::<Vec<_>>(), [true, false]);
    server.s.now(|a| a.watch[0].health = 30.0);
    assert_eq!(told(&server).worth(&now), Worth::Nothing);
    server.s.now(|a| a.watch[0].away = Away::Going(9.0));
    let going = told(&server);
    assert_eq!(going.worth(&now), Worth::Now);
    server.s.now(|a| a.watch[0].away = Away::Going(8.0));
    assert_eq!(told(&server).worth(&going), Worth::Nothing);
    let word: Told = serde_json::from_str(&serde_json::to_string(&now).unwrap()).unwrap();

    let mut mine = Yard::with(Some(watch()));
    mine.s.ground(|g| g.runs = Runs::Told);
    mine.tick();
    mine.person_at(Vec3::new(5.0, 0.0, 30.0));
    let hears = |y: &Yard, word: Told| y.s.now(|a| crate::attack_told::take(a, word, &y.s.data));
    hears(&mine, word.clone());
    mine.run(0.3);
    let first = mine.seen();
    assert!(first.len() == 1 && first[0].0.distance(post(0)) < 0.01, "{first:?}");
    let e = mine.all()[0].entity;
    hears(&mine, word);
    mine.tick();
    assert!(e.is_some() && mine.all()[0].entity == e, "the same body after the next word");
    assert_eq!(mine.s.world.query::<(&Name, &OnWatch)>().iter().map(|(n, _)| n.0.clone()).collect::<Vec<_>>(), [mine.all()[0].name.clone()]);
}

/// THE SHIPPED WATCH, ALONE, AGAINST THE SHIPPED KINDS: on Few they keep the market in most attacks, and in more of them than on
/// Normal; and on neither is it always the same. (Nobody else is there. The yard is the test's, and the numbers are the game's.)
///
/// RED 2026-12-23 with they only watch.
#[test]
fn on_few_the_watch_alone_mostly_holds() {
    let read = |name: &str| std::fs::read(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join(name)).unwrap();
    let theirs = Ways::from_ron(&read(WAYS_FILE)).unwrap().ways[0].watch.clone().expect("the market has a watch");
    let real = Schedule::from_ron(&read(SCHEDULE_FILE)).unwrap();
    let parts = species::tests::shipped();
    let family = real.attacks.iter().find_map(|r| if let Comes::Family(f) = &r.comes { Some(f.clone()) } else { None }).expect("a family comes");
    let held = |level: Level| {
        let kinds = (0..24_u32).filter_map(|c| parts.make(&family, c * 977 + 5));
        kinds
            .map(|kind| {
                let mut y = Yard::with(Some(Watch { posts: vec![(6.0, 8.0), (9.0, 8.0), (6.0, 6.5), (9.0, 6.5)], ..theirs.clone() }));
                // A person with nothing in their hands, somewhere else aboard.
                let me = points(100.0, crate::combat::UNARMED_DAMAGE / crate::combat::SWING_S);
                let count = how_many(real.levels[&level].share, me + 4.0 * points(theirs.health, theirs.blow / theirs.every_s), kind.points(), real.attacks[0].most);
                y.warned(count, |k| *k = kind.clone());
                y.until(600.0, |y| y.s.stage().is_none() || y.s.stage() == Some(Stage::Held));
                y.s.stage().is_none() && matches!(y.s.now(|a| a.last), Some(Outcome::Stopped | Outcome::Held))
            })
            .filter(|held| *held)
            .count()
    };
    let (few, normal) = (held(Level::Few), held(Level::Normal));
    println!("WATCH alone holds {few} of 24 on Few, {normal} of 24 on Normal");
    assert!(few > normal && few >= 14 && normal >= 2, "{few} on Few, {normal} on Normal");
}
