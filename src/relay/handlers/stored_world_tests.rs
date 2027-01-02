//! What a start makes of a stored world that is broken (stored_world.rs). The same over a real erase: relay/features.rs
//! `an_erase_then_a_crash_does_not_bring_back_the_erased_progress`.

use super::*;

const ANN: &str = "a11ce0de01";
const BOB: &str = "b0b0b0de02";
const DAY: f64 = 86_400.0;

fn text(db: &Storage, row: &str) -> Option<String> {
    db.load_game_world(row).unwrap().map(|r| r.snapshot_json)
}

/// The meals in every store, the fewest first: the world's things are held in no order.
fn meals(world: &GameWorld) -> Vec<f64> {
    let mut all: Vec<f64> = world.entities.values().filter(|e| e.entity_type == "food_store").map(|e| e.components["meals"].as_f64().unwrap()).collect();
    all.sort_by(f64::total_cmp);
    all
}

/// A world two days old: Ann and Bob in it, 37 meals in every store, the lamps of a ring out. And one of its crew.
fn lived_in() -> (GameWorld, u64) {
    let mut world = GameWorld::new();
    world.game_time = 2.0 * DAY;
    for e in world.entities.values_mut().filter(|e| e.entity_type == "food_store") {
        e.components["meals"] = serde_json::json!(37.0);
    }
    world.spawn_player(ANN, [80.0, 1.7, 40.0]);
    world.spawn_player(BOB, [81.0, 1.7, 40.0]);
    assert!(world.air_fail("lamps_out", 0));
    assert!(meals(&world).len() >= 2, "the shipped ship has its stores");
    let crew = world.entities.things().iter().find(|(_, e)| e.components.get("chore_agent").is_some()).map(|(id, _)| *id);
    (world, crew.expect("the shipped ship has its crew"))
}

/// ONE THING THAT CANNOT BE READ COSTS THAT THING: one of the crew is stored turned by an infinite angle. The clock, the stores and the
/// air are back, nobody gets an id that was given out before, the owner is told, and the row is kept
/// as it was after the next save has written over it.
#[test]
fn one_thing_that_cannot_be_read_costs_that_thing() {
    let db = Storage::open_temp("stored_world_one");
    let (mut world, crew) = lived_in();
    world.entities.get_mut(&crew).unwrap().rotation[1] = f32::INFINITY;
    world.save_to_db(&db).unwrap();
    let broken = text(&db, GameWorld::PERSIST_KEY);

    let mut after = GameWorld::new();
    assert!(after.restore_from_db(&db));
    assert_eq!(after.unread_at_start, Some(Unread::LeftOut { count: 1 }));
    assert_eq!(after.game_time, 2.0 * DAY, "the clock");
    assert!(meals(&after).iter().all(|m| *m == 37.0), "the stores: {:?}", meals(&after));
    assert_eq!(after.air_events, world.air_events, "the air");
    assert!(after.spawn_player("cc03", [80.0, 1.7, 40.0]) >= world.next_entity_id, "an id that was given out before");
    after.save_to_db(&db).unwrap();
    assert_eq!(text(&db, &unread_key()), broken, "what could not be read is kept as it was");
    assert_eq!(text(&db, &before_key()), None, "and is no copy to go back to");

    let mut next = GameWorld::new();
    assert!(next.restore_from_db(&db));
    assert_eq!(next.unread_at_start, None, "the next start reads all of it");
    assert!(text(&db, &before_key()).is_some());
}

/// A ROW THAT IS NO WORLD GIVES WAY TO THE COPY OF THE START BEFORE, by its own clock and count of ids. Nobody stands in
/// that copy. No meal of a week ago is overdue all at once, and lamps that went out then have not been out ever since.
#[test]
fn a_row_that_is_no_world_gives_way_to_the_copy_before_it() {
    let db = Storage::open_temp("stored_world_before");
    lived_in().0.save_to_db(&db).unwrap();
    assert!(GameWorld::new().restore_from_db(&db), "a start that reads everything");
    let copy = text(&db, &before_key()).expect("keeps a copy");
    assert!(!copy.contains(ANN) && !copy.contains(BOB), "nobody stands in it");
    let cut_off = r#"{"entities":{"7":{"entity_type":"play"#;
    db.save_game_world(GameWorld::PERSIST_KEY, cut_off, 9.0 * DAY, 5_000).unwrap();

    let mut after = GameWorld::new();
    assert!(after.restore_from_db(&db));
    assert_eq!(after.unread_at_start, Some(Unread::OlderCopy));
    assert_eq!((after.game_time, after.next_entity_id >= 5_000), (9.0 * DAY, true), "the clock and the ids go on");
    assert!(meals(&after).iter().all(|m| *m == 37.0), "the stores of the start before: {:?}", meals(&after));
    assert!(after.air_events.is_empty(), "the air is whole: {:?}", after.air_events);
    let next_meals: Vec<f64> = after.entities.values().filter_map(|e| e.components.get("next_meal_at")?.as_f64()).collect();
    assert!(!next_meals.is_empty() && next_meals.iter().all(|at| *at > after.game_time), "{next_meals:?} at {}", after.game_time);
    after.save_to_db(&db).unwrap();
    assert_eq!(text(&db, &unread_key()).as_deref(), Some(cut_off));
    assert_eq!(text(&db, &before_key()), Some(copy), "the copy stays until a start reads everything");
}

/// WITH NO COPY TO GO BACK TO, the clock and the ids still go on: also when the text is no text at all.
#[test]
fn with_no_copy_the_clock_and_the_ids_still_go_on() {
    let db = Storage::open_temp("stored_world_anew");
    db.save_game_world(GameWorld::PERSIST_KEY, "", 3.0 * DAY, 700).unwrap();
    db.with_conn(|c| c.execute("UPDATE game_world_snapshots SET snapshot_json = CAST(X'FF7BFE' AS TEXT)", [])).unwrap();
    let mut world = GameWorld::new();
    assert!(world.restore_from_db(&db));
    assert_eq!(world.unread_at_start, Some(Unread::StartedAnew));
    assert_eq!((world.game_time, world.next_entity_id >= 700), (3.0 * DAY, true));
    assert_eq!(meals(&world), meals(&GameWorld::new()), "the ship as its files make it");
}

/// WHOEVER ERASES THEIR ACCOUNT STANDS IN NO STORED WORLD, not in the row that was kept because it could not be read
/// either; one that is no world at all goes whole. The others stay in it.
#[test]
fn an_erased_account_stands_in_no_stored_world() {
    let db = Storage::open_temp("stored_world_erase");
    let (world, _) = lived_in();
    world.save_to_db(&db).unwrap();
    assert!(!text(&db, GameWorld::PERSIST_KEY).unwrap().contains(ANN), "nobody aboard is stored");
    // As until 2027-01-01, when a save wrote down who was aboard.
    let mut older: Value = serde_json::from_str(&text(&db, GameWorld::PERSIST_KEY).unwrap()).unwrap();
    for (id, e) in world.entities.people() {
        older["entities"][id.to_string()] = serde_json::to_value(e).unwrap();
    }
    db.save_game_world(GameWorld::PERSIST_KEY, &older.to_string(), world.game_time, world.next_entity_id).unwrap();
    db.copy_game_world(GameWorld::PERSIST_KEY, &unread_key()).unwrap();
    db.save_game_world("cut off", &format!(r#"{{"entities":{{"7":{{"owner":"{ANN}""#), 0.0, 1).unwrap();

    assert_eq!(db.erase_from_stored_worlds(ANN).unwrap(), 3);
    for row in [GameWorld::PERSIST_KEY.to_string(), unread_key()] {
        let left = text(&db, &row).expect("the world stays");
        assert!(!left.contains(ANN) && left.contains(BOB), "{row}");
    }
    assert_eq!(text(&db, "cut off"), None);
    assert_eq!(db.erase_from_stored_worlds(ANN).unwrap(), 0);
    let mut after = GameWorld::new();
    assert!(after.restore_from_db(&db));
    assert_eq!((after.unread_at_start, meals(&after)[0]), (None, 37.0), "and it reads as before");
}
