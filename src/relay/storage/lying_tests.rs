//! Tests of the table of things that lie in the shared world (lying.rs): one thing is in one place.

use super::*;

const T0: Now = Now { real_s: 1_800_000_000, world_s: 5000.0 };

fn db(tag: &str) -> Storage {
    Storage::open_temp(&format!("lying_{tag}"))
}

/// Seconds after the first moment, in both clocks; the world's runs twice as fast here.
fn at(s: i64) -> Now {
    Now { real_s: T0.real_s + s, world_s: T0.world_s + 2.0 * s as f64 }
}

fn is_food(id: &str) -> bool {
    id == "bread_0"
}

fn goods(item: &str) -> Goods {
    Goods { item: item.into(), qty: 2, wear: 7, quality: 3, age_s: 100.0 }
}

fn thing(key: &str, id: &str, item: &str) -> Lying {
    Lying { id: id.into(), goods: goods(item), at: [1.0, 2.0, 3.0], by: key.to_uppercase(), by_key: key.into(), lent: false }
}

/// `key` puts `item` down `s` seconds after the first moment, as their game's `id`: its id there, and what came home for it.
fn lies(db: &Storage, key: &str, id: &str, item: &str, s: i64, rules: &Rules) -> (String, Vec<Gone>) {
    match db.put_down(&format!("home-{key}"), thing(key, id, item), None, at(s), rules, &is_food).unwrap() {
        PutDown::Lies(l, over) => (l.id, over),
        other => panic!("{id}: {other:?}"),
    }
}

/// The same, held out to `to`: its id there, or None if `key` holds something out already.
fn offers(db: &Storage, key: &str, to: &str, id: &str, item: &str, s: i64, rules: &Rules) -> Option<String> {
    match db.put_down(&format!("home-{key}"), thing(key, id, item), Some(to), at(s), rules, &is_food).unwrap() {
        PutDown::Lies(l, over) => {
            assert!(over.is_empty(), "nothing makes room for it: {over:?}");
            Some(l.id)
        }
        PutDown::HandsFull => None,
        other => panic!("{id}: {other:?}"),
    }
}

fn ways(db: &Storage, key: &str) -> Vec<(Way, String)> {
    let mut all: Vec<_> = db.moves_of(key, &format!("home-{key}")).unwrap().into_iter().map(|m| (m.way, m.goods.item)).collect();
    all.sort_by(|a, b| (a.0.as_str(), &a.1).cmp(&(b.0.as_str(), &b.1)));
    all
}

/// A THING IS IN ONE PLACE: with whoever put it down, on the floor, or with the first who picks it up, and on no list twice.
/// It comes as it was, and food as old as it is by then.
///
/// RED 2026-12-23 with each of: said again, it lies there twice; picked up and still there; nobody writes down who has it; it
/// ages by the wall clock; rope ages; the list of another home; both have it.
/// Red again 2026-12-23 with nobody writes down who has it.
#[test]
fn a_thing_is_in_one_place() {
    let (db, rules) = (db("one_place"), Rules::default());
    let (id, over) = lies(&db, "ada", "d1", "bread_0", 0, &rules);
    assert!(over.is_empty() && id != "d1", "it has an id of the server's own");
    assert_eq!(db.all_lying().unwrap(), [Lying { id: id.clone(), ..thing("ada", "d1", "bread_0") }]);
    // Said again, because the answer was lost.
    assert_eq!(db.put_down("home-ada", thing("ada", "d1", "bread_0"), None, at(5), &rules, &is_food).unwrap(), PutDown::Already);
    assert_eq!(db.all_lying().unwrap().len(), 1);

    let gone = db.pick_up("ben", "home-ben", &id, at(30), &is_food).unwrap().expect("it lies there");
    assert_eq!((gone.id.as_str(), gone.to.as_str(), gone.home.as_str(), gone.line.way), (id.as_str(), "ben", "home-ben", Way::Up));
    assert_eq!(gone.line.goods, Goods { age_s: 160.0, ..goods("bread_0") });
    assert_eq!(db.pick_up("cyn", "home-cyn", &id, at(30), &is_food).unwrap(), None, "somebody has it");
    assert_eq!(db.pick_up("ben", "home-ben", &id, at(31), &is_food).unwrap(), None, "nor does it come twice");
    assert!(db.all_lying().unwrap().is_empty() && db.lying(&id).unwrap().is_none());
    assert_eq!(db.moves_of("ben", "home-ben").unwrap(), [gone.line]);
    assert_eq!((ways(&db, "ada"), ways(&db, "cyn").len()), (vec![(Way::Down, "bread_0".to_string())], 0));
    assert!(db.moves_of("ben", "home-ada").unwrap().is_empty(), "each home has a list of its own");
    // Only food ages.
    let (id, _) = lies(&db, "ada", "d2", "rope_0", 0, &rules);
    assert_eq!(db.pick_up("ben", "home-ben", &id, at(500), &is_food).unwrap().unwrap().line.goods, goods("rope_0"));
}

/// THE LIST DOES NOT SAY WHO GAVE TO WHOM: the line of whoever put a thing down and the line of whoever picked it up have
/// nothing in common but the thing.
///
/// RED 2026-12-23 with the same id on both lists.
#[test]
fn the_lists_do_not_say_who_gave_to_whom() {
    let db = db("nobody_s_friends");
    let (id, _) = lies(&db, "ada", "d1", "rope_0", 0, &Rules::default());
    db.pick_up("ben", "home-ben", &id, at(9), &is_food).unwrap().unwrap();
    let ids: Vec<String> = ["ada", "ben"].iter().flat_map(|k| db.moves_of(k, &format!("home-{k}")).unwrap()).map(|m| m.id).collect();
    assert!(ids.len() == 2 && ids[0] == "d1" && ids[1] != "d1" && ids[1] != id, "{ids:?}, where it was {id}");
}

/// WHAT NOBODY TAKES COMES HOME to whoever put it down: after ten minutes, and the oldest when one person has too many
/// there, or everybody together has.
///
/// RED 2026-12-23 with each of: no most on a server; only ones own make room; never tidied.
/// Red again 2026-12-23 with never tidied.
#[test]
fn what_nobody_takes_is_brought_home() {
    let (db, rules) = (db("home"), Rules { most_own: 2, most_all: 3, ..Rules::default() });
    lies(&db, "ada", "a1", "one", 0, &rules);
    lies(&db, "ada", "a2", "two", 1, &rules);
    let (_, over) = lies(&db, "ada", "a3", "three", 2, &rules);
    assert_eq!(over.iter().map(|g| (g.to.as_str(), g.home.as_str(), g.line.way, g.line.goods.item.as_str())).collect::<Vec<_>>(), [("ada", "home-ada", Way::Home, "one")]);
    assert!(lies(&db, "ben", "b1", "four", 3, &rules).1.is_empty());
    let (_, over) = lies(&db, "ben", "b2", "five", 4, &rules);
    assert_eq!(over.iter().map(|g| (g.to.as_str(), g.line.goods.item.as_str())).collect::<Vec<_>>(), [("ada", "two")], "the oldest of anybody's");

    assert!(db.tidy_up(at(601), &rules, &is_food).unwrap().is_empty());
    let late = db.tidy_up(at(603), &rules, &is_food).unwrap();
    assert_eq!(late.iter().map(|g| (g.to.as_str(), g.line.goods.item.as_str())).collect::<Vec<_>>(), [("ada", "three"), ("ben", "four")]);
    assert_eq!(db.all_lying().unwrap().iter().map(|l| l.goods.item.clone()).collect::<Vec<_>>(), ["five"]);
    let all = |way| ["one", "three", "two"].map(|i| (way, i.to_string()));
    assert_eq!(ways(&db, "ada"), [all(Way::Down), all(Way::Home)].concat());
}

/// WHAT IS HELD OUT TO SOMEBODY IS THEIRS TO TAKE and nobody else's, and it lies nowhere: nobody is shown it. One thing at a
/// time. The lists do not say whose hand it came from.
///
/// RED 2026-12-23 with each of: anybody takes it; it lies there for everybody; two things at once; one hand for all of them; it
/// counts among what lies there; it was between nobody.
#[test]
fn what_is_held_out_is_one_persons_to_take() {
    let (db, rules) = (db("offer"), Rules { most_own: 1, most_all: 1, ..Rules::default() });
    lies(&db, "ada", "d1", "rope_0", 0, &rules);
    let id = offers(&db, "ada", "ben", "o1", "bread_0", 0, &rules).unwrap();
    assert_eq!(db.all_lying().unwrap().iter().map(|l| l.goods.item.as_str()).collect::<Vec<_>>(), ["rope_0"]);
    assert_eq!(db.lying(&id).unwrap().map(|(l, held_out)| (l.goods, held_out)), Some((goods("bread_0"), true)));
    assert_eq!(offers(&db, "ada", "cyn", "o2", "hat", 1, &rules), None, "her hand is full");
    assert_eq!(ways(&db, "ada").len(), 2, "nothing of that is kept");
    let (_, over) = lies(&db, "ada", "d2", "rope_0", 1, &rules);
    assert_eq!(over.iter().map(|g| g.line.goods.item.as_str()).collect::<Vec<_>>(), ["rope_0"], "nor does it count among what lies there");
    assert!(offers(&db, "cyn", "ben", "o1", "hat", 1, &rules).is_some(), "Cyn's is her own");
    for key in ["cyn", "ada"] {
        assert_eq!(db.pick_up(key, &format!("home-{key}"), &id, at(2), &is_food).unwrap(), None, "{key}");
    }
    let gone = db.pick_up("ben", "home-ben", &id, at(30), &is_food).unwrap().expect("it is held out to him");
    assert_eq!((gone.between, gone.line.way, gone.line.goods.age_s), (Some(["ada".to_string(), "ben".into()]), Way::Up, 160.0));
    assert!(offers(&db, "ada", "ben", "o3", "hat", 31, &rules).is_some(), "her hand is free again");
    // One that lies there was between nobody.
    let rope = db.all_lying().unwrap().remove(0).id;
    assert_eq!(db.pick_up("ben", "home-ben", &rope, at(31), &is_food).unwrap().unwrap().between, None);
}

/// NOT TAKEN, IT IS BACK IN THE HAND of whoever held it out: when either of the two says so, or after its minute.
///
/// RED 2026-12-23 with each of: not taken, it goes home; anybody calls it off; what lies there is called off; held out for ten
/// minutes.
#[test]
fn what_is_not_taken_goes_back() {
    let (db, rules) = (db("back"), Rules::default());
    let (floor, _) = lies(&db, "ada", "d1", "rope_0", 0, &rules);
    assert_eq!(db.call_off("ada", &floor, at(0), &is_food).unwrap(), None, "that lies there for anybody");
    for (n, key) in ["ada", "ben"].iter().enumerate() {
        let id = offers(&db, "ada", "ben", &format!("o{n}"), "hat", 0, &rules).unwrap();
        assert_eq!(db.call_off("cyn", &id, at(1), &is_food).unwrap(), None, "it is none of hers");
        let gone = db.call_off(key, &id, at(1), &is_food).unwrap().unwrap();
        assert_eq!((gone.to.as_str(), gone.home.as_str(), gone.line.way, gone.between), ("ada", "home-ada", Way::Back, Some(["ada".to_string(), "ben".into()])));
        assert_eq!(db.call_off(key, &id, at(1), &is_food).unwrap(), None, "once");
    }
    let id = offers(&db, "ada", "ben", "late", "bread_0", 10, &rules).unwrap();
    assert!(db.tidy_up(at(69), &rules, &is_food).unwrap().is_empty(), "nor does the rope go home yet");
    let late = db.tidy_up(at(70), &rules, &is_food).unwrap();
    assert_eq!(late.iter().map(|g| (g.id.as_str(), g.to.as_str(), g.line.way, g.line.goods.age_s)).collect::<Vec<_>>(), [(id.as_str(), "ada", Way::Back, 220.0)]);
    assert_eq!((ways(&db, "ada").iter().filter(|(w, _)| *w == Way::Back).count(), ways(&db, "ben").len()), (3, 0));
}

/// A LIST IS IN THE ORDER IN WHICH IT HAPPENED, whatever the lines are called.
///
/// RED 2026-12-23 with a list in any order.
#[test]
fn a_list_is_in_its_order() {
    let (db, rules) = (db("order"), Rules::default());
    for (i, id) in ["z", "a", "m"].iter().enumerate() {
        let (there, _) = lies(&db, "ada", id, id, i as i64, &rules);
        db.pick_up("ada", "home-ada", &there, at(i as i64), &is_food).unwrap().unwrap();
    }
    let all: Vec<(Way, String)> = db.moves_of("ada", "home-ada").unwrap().into_iter().map(|m| (m.way, m.goods.item)).collect();
    assert_eq!(all, ["z", "a", "m"].iter().flat_map(|i| [Way::Down, Way::Up].map(|w| (w, i.to_string()))).collect::<Vec<_>>());
}

/// WHAT CAME TO SOMEBODY IS NOT FORGOTTEN before their own game has saved it, however long they stay away; that they put
/// something down is, after its days.
///
/// RED 2026-12-23 with each of: what came is forgotten; anybody says that it is saved.
#[test]
fn what_came_is_kept_until_it_is_saved() {
    let (db, rules) = (db("had"), Rules { most_own: 1, ..Rules::default() });
    let (rope, _) = lies(&db, "ada", "d1", "rope_0", 0, &rules);
    let up = db.pick_up("ada", "home-ada", &rope, at(0), &is_food).unwrap().unwrap().line;
    lies(&db, "ada", "d2", "one", 0, &rules);
    let home = lies(&db, "ada", "d3", "two", 1, &rules).1.remove(0).line;
    db.with_conn(|c| c.execute("UPDATE thing_moves SET real_day = real_day - 100", [])).unwrap();
    let left = || {
        db.tidy_up(at(1), &rules, &is_food).unwrap();
        db.moves_of("ada", "home-ada").unwrap().into_iter().map(|m| (m.id, m.had)).collect::<Vec<_>>()
    };
    assert_eq!(left(), [(up.id.clone(), false), (home.id.clone(), false)]);
    for (key, at_home) in [("ben", "home-ada"), ("ada", "home-ben")] {
        db.moves_had(key, at_home, &[up.id.clone(), home.id.clone()]).unwrap();
    }
    assert_eq!(left().len(), 2, "that was said by somebody else, or of another home");
    db.moves_had("ada", "home-ada", &[up.id.clone()]).unwrap();
    assert_eq!(left(), [(home.id, false)]);
}

/// SO MANY A DAY, each person for themselves; and the lines are forgotten after their days.
///
/// RED 2026-12-23 with each of: as many a day as you like; a list for ever.
#[test]
fn so_many_a_day_and_no_line_for_ever() {
    let (db, rules) = (db("a_day"), Rules { most_a_day: 2, ..Rules::default() });
    lies(&db, "ada", "a1", "one", 0, &rules);
    lies(&db, "ada", "a2", "two", 0, &rules);
    assert_eq!(db.put_down("home-ada", thing("ada", "a3", "three"), None, at(0), &rules, &is_food).unwrap(), PutDown::TooMany);
    assert_eq!((db.all_lying().unwrap().len(), ways(&db, "ada").len()), (2, 2), "nothing of it is kept");
    lies(&db, "ben", "a1", "one", 0, &rules);
    let days_ago = |n: i64| db.with_conn(|c| c.execute("UPDATE thing_moves SET real_day = ?1 WHERE public_key = 'ada'", params![real_day_now() - n])).unwrap();
    days_ago(14);
    db.tidy_up(at(1), &rules, &is_food).unwrap();
    assert_eq!((ways(&db, "ada").len(), ways(&db, "ben").len()), (2, 1));
    days_ago(15);
    db.tidy_up(at(1), &rules, &is_food).unwrap();
    assert_eq!((ways(&db, "ada").len(), ways(&db, "ben").len()), (0, 1));
}

/// AN ACCOUNT'S EXPORT LISTS IT AND ITS ERASE TAKES IT: what they put down and nobody has, and their own list; somebody
/// else's stay.
///
/// RED 2026-12-23 with each of: the erase forgets the floor; the export forgets the list.
#[test]
fn an_account_takes_its_things_along() {
    let (db, rules) = (db("account"), Rules::default());
    for key in ["ada", "ben"] {
        lies(&db, key, "d1", "rope_0", 0, &rules);
    }
    let export = db.export_account("ada", "Ada");
    for table in ["lying_things", "thing_moves"] {
        assert_eq!(export[table].as_array().map(|a| a.len()), Some(1), "{table}: {}", export[table]);
    }
    let receipt = db.delete_account("ada", "Ada");
    for table in ["lying_things", "thing_moves"] {
        assert!(receipt.iter().any(|(t, n)| t == table && *n == 1), "{table}: {receipt:?}");
    }
    assert_eq!((db.all_lying().unwrap().iter().map(|l| l.by_key.clone()).collect::<Vec<_>>(), ways(&db, "ada").len(), ways(&db, "ben").len()), (vec!["ben".to_string()], 0, 1));
}
