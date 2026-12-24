//! What is put out for them (`attack_gifts`), in the attacks' own test yard: a mark for food and one for water on its floor.

use super::*;
use crate::attack_gifts::{self, Gifts};
use crate::attack_told::{Told, Worth};
use crate::inventory::{Inventory, ItemRegistry};

fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

/// The yard with its two marks, a person with five loaves and an apple, and `count` attackers of a kind that wants `wants`, warned of.
fn yard(wants: Option<&str>, count: u32) -> Scene {
    let mut s = made();
    s.data.insert(WAYS_KEY, ways(5000.0));
    let one = |id: &str, at: &str, what: &str| format!(r#"(id: "{id}", name: "n", way: "shop", at: {at}, {what}, size: (0.3, 0.2, 0.2), colour: (1.0, 1.0, 1.0))"#);
    let all = format!("(takes_s: 2.0, gifts: [{}, {}])", one("food", "(4.0, 3.0)", r#"any: Some("food"), but_not: ["drink"]"#), one("water", "(5.5, 1.5)", r#"items: ["water_jerrycan_0"]"#));
    s.data.insert(attack_gifts::KEY, Gifts::from_ron(all.as_bytes()).expect("the test's gifts read"));
    let mut jobs = jobs();
    for id in ["food", "water"] {
        let job = format!(r#"(id: "put_{id}", does: Give("{id}"), work_s: 1.0, what: "w", why: "w", did: "attack.job.gun_on_did", practice: "door_work.gift", sound: none)"#);
        jobs.jobs.push(ron::from_str(&job).expect("the test's job reads"));
    }
    s.data.insert(attack_jobs::KEY, jobs);
    s.data.insert("item_registry", ItemRegistry::from_csv(&std::fs::read(root().join("items.csv")).unwrap()).expect("items.csv parses"));
    let mut pack = Inventory::new(8);
    pack.add_item("bread_0", 5, 10);
    pack.add_item("fruit_apple_0", 1, 20);
    let me = s.world.query::<(hecs::Entity, &Controllable)>().iter().next().map(|(e, _)| e).unwrap();
    s.world.insert_one(me, pack).unwrap();
    let kind = Sheet { wants: wants.map(String::from), ..one_that(&s, |k| k.part("skin") == Some("bare") && k.part("mind") == Some("keen")) };
    s.start();
    s.now(|a| {
        let now = a.now.as_mut().unwrap();
        (now.kind, now.count) = (Some(kind), count);
    });
    s
}

fn at(id: &str) -> Target {
    Target::Gift(id.into())
}

fn bread(s: &Scene) -> u32 {
    s.world.query::<&Inventory>().iter().map(|p| p.count_item("bread_0")).sum()
}

/// EACH WHO CAME FOR IT TAKES ONE AND GOES. Nobody strikes a blow, the door is not touched, and whoever put it out is thanked
/// and paid as for a fight. One press puts down one for each of them and no more, out of the person's own pack.
///
/// RED 2026-12-23 with none taken off what lies there: still three of three once they had gone.
#[test]
fn those_who_came_for_it_take_one_and_go() {
    let mut s = yard(Some("food"), 3);
    assert!(s.press_at(at("food")));
    s.work_done();
    assert_eq!((s.now(|a| a.now.as_ref().unwrap().gifts.clone()), bread(&s)), (BTreeMap::from([("food".to_string(), 3)]), 2));
    assert!(!s.press_at(at("food")), "one for each of them is there");
    s.until(Some(Stage::Approach), 30.0);
    let mut had = 0;
    s.until(Some(Stage::Retreat), 60.0);
    s.now(|a| {
        let now = a.now.as_ref().unwrap();
        assert_eq!((now.door, now.forced, now.gifts.get("food")), (5000.0, false, Some(&0)));
        had += now.bodies.iter().filter(|b| b.is == BodyIs::Gone || b.drawn == attack_gifts::Drawn::Had).count();
    });
    assert_eq!(had, 3);
    s.until(None, 60.0);
    assert_eq!((s.now(|a| a.last), s.credits(), bread(&s), s.creatures()), (Some(Outcome::Held), 125, 2, 0));
}

/// A KIND THAT CAME FOR SOMETHING ELSE TAKES NO NOTICE: it is at the door as ever, and when it is over what nobody took is the
/// person's again.
///
/// RED 2026-12-23 with any gift drawing whatever wants anything: they never came to the door.
#[test]
fn a_kind_that_wants_something_else_takes_no_notice() {
    for wants in [Some("water"), None] {
        let mut s = yard(wants, 2);
        assert!(s.press_at(at("food")));
        s.work_done();
        assert_eq!(bread(&s), 3);
        s.until(Some(Stage::Breach), 60.0);
        for _ in 0..(5.0 / DT) as usize {
            s.tick();
        }
        assert!(s.now(|a| a.now.as_ref().unwrap().door) < 5000.0, "{wants:?}: nobody is at the door");
        s.until(None, 200.0);
        assert_eq!((bread(&s), s.now(|a| a.part(ME).gave.values().map(Vec::len).sum::<usize>())), (5, 0), "{wants:?}");
    }
}

/// WITH ONE TOO FEW, ONE OF THEM GOES ON TO THE DOOR; and one more put out while it is at it draws that one off too.
///
/// RED 2026-12-23 with the same: all of them went home with the same one.
#[test]
fn with_one_too_few_one_goes_on_to_the_door() {
    let mut s = yard(Some("food"), 2);
    s.now(|a| a.now.as_mut().unwrap().gifts.insert("food".into(), 1));
    s.until(Some(Stage::Breach), 60.0);
    for _ in 0..(20.0 / DT) as usize {
        s.tick();
    }
    let (door, here) = s.now(|a| (a.now.as_ref().unwrap().door, a.about()));
    assert!(door < 5000.0 && here == 1, "the door at {door}, {here} about");
    s.now(|a| *a.now.as_mut().unwrap().gifts.get_mut("food").unwrap() += 1);
    s.until(Some(Stage::Retreat), 30.0);
    let (after, forced) = s.now(|a| (a.now.as_ref().unwrap().door, a.now.as_ref().unwrap().forced));
    assert!(!forced && door - after < 100.0, "{door} to {after}");
    s.until(None, 60.0);
    assert_eq!(s.now(|a| a.last), Some(Outcome::Held));
}

/// IN A DRILL NOTHING IS TAKEN FROM ANYBODY: whoever plays them goes home as they would, and the pack is as it was.
#[test]
fn in_a_drill_the_pack_is_as_it_was() {
    let mut s = yard(Some("food"), 2);
    s.now(|a| a.now.as_mut().unwrap().drill = true);
    assert!(s.press_at(at("food")));
    s.work_done();
    assert_eq!((bread(&s), s.now(|a| a.now.as_ref().unwrap().gifts["food"])), (5, 2));
    s.until(None, 120.0);
    assert_eq!((bread(&s), s.credits(), s.now(|a| a.now.is_some())), (5, 100, false));
}

/// NOBODY PUTS ANYTHING OUT ONCE THEY ARE IN, or while no attack is on.
///
/// RED 2026-12-23 with what lies there drawing them at every step: one that was in turned back for it.
#[test]
fn it_is_too_late_once_they_are_in() {
    let mut s = yard(Some("food"), 2);
    s.now(|a| a.now.as_mut().unwrap().door = 1.0);
    s.until(Some(Stage::Inside), 90.0);
    assert!(!s.press_at(at("food")));
    // Nor does one that is in go back for what was left lying there.
    s.now(|a| a.now.as_mut().unwrap().gifts.insert("food".into(), 2));
    (0..40).for_each(|_| s.tick());
    s.now(|a| assert!(a.now.as_ref().unwrap().bodies.iter().all(|b| b.drawn == attack_gifts::Drawn::Not)));
    s.now(|a| a.now = None);
    assert!(!s.press_at(at("food")));
}

/// WHAT OF A PERSON'S THINGS WILL DO, with the shipped data: any food on the mark for food, but no drink; and a full jerrycan on the one
/// for water. And everything a shipped kind can want has a mark.
///
/// RED 2026-12-23 with `but_not` left out: a bottle of water did on the mark for food.
#[test]
fn what_will_do_is_what_is_meant() {
    let all = Gifts::from_ron(&std::fs::read(root().join(attack_gifts::FILE)).unwrap()).expect("the shipped file reads");
    let items = ItemRegistry::from_csv(&std::fs::read(root().join("items.csv")).unwrap()).unwrap();
    let does = |gift: &str, item: &str| all.get(gift).unwrap().is(&items.items[item]);
    assert!(does("food", "bread_0") && does("food", "ration_basic_0") && does("food", "fruit_apple_0"));
    assert!(!does("food", "water_bottle_0") && !does("food", "ors_solution_0") && !does("food", "water_jerrycan_0"));
    assert!(does("water", "water_jerrycan_0") && !does("water", "water_jerrycan_empty_0") && !does("water", "bread_0"));
    assert!(does("power", "battery_pack_0") && does("power", "battery_large_0") && !does("power", "battery_bank_0") && !does("power", "lantern_battery_0") && !does("power", "bread_0"));
    let parts = Parts::load(&root()).unwrap();
    let wanted: Vec<&str> = parts.list("wants").iter().filter_map(|p| p.wants.as_deref()).collect();
    assert!(wanted.len() >= 2 && wanted.iter().all(|w| all.get(w).is_some()) && all.gifts.iter().all(|g| wanted.contains(&g.id.as_str())), "{wanted:?}");
    for (was, wrong) in [("takes_s: 4.0", "takes_s: 0.0"), (r#"items: ["water_jerrycan_0"]"#, "items: []"), ("size: (0.17,", "size: (0.0,")] {
        let text = std::fs::read_to_string(root().join(attack_gifts::FILE)).unwrap();
        assert!(text.contains(was) && Gifts::from_ron(text.replacen(was, wrong, 1).as_bytes()).is_err(), "{wrong} was taken");
    }
}

/// A SERVER SAYS AT ONCE when something has been put out, or taken.
#[test]
fn a_server_tells_of_each_at_once() {
    let mut s = yard(Some("food"), 2);
    let before = s.now(|a| Told::of(a));
    s.now(|a| a.now.as_mut().unwrap().gifts.insert("food".into(), 1));
    s.tick();
    let after = s.now(|a| Told::of(a));
    assert_eq!((after.worth(&before), after.now.unwrap().gifts["food"]), (Worth::Now, 1));
}
