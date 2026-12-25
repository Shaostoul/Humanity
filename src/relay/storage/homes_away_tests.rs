//! What is kept of homes whose holders stay away (homes_away.rs), on a database of its own.

use super::{today, LetGo};
use crate::relay::storage::{NewPiece, Storage, StoredPiece};

const SHIP: &str = "mothership-1";
const PLOTS: [&str; 3] = ["p1", "p2", "p3"];

fn piece(frame: &str, owner: &str, x: f32) -> NewPiece {
    NewPiece {
        world_id: SHIP.into(),
        frame: frame.into(),
        blueprint_id: "wood_wall".into(),
        position: [x, 0.0, 12.0],
        rotation: [0.0, 0.0, 0.0, 1.0],
        scale: [2.0, 3.0, 0.2],
        owner_did: owner.into(),
        placed_at_ms: 1_791_000_000_000,
    }
}

/// Ann on p1, Bea on p2 and Cy on p3, last here on these days.
fn ship(tag: &str, days: [i64; 3]) -> Storage {
    let db = Storage::open_temp(&format!("homes_away_{tag}"));
    for ((owner, plot), day) in ["did:hum:ann", "did:hum:bea", "did:hum:cy"].into_iter().zip(PLOTS).zip(days) {
        assert_eq!(db.claim_plot(SHIP, owner, &PLOTS, &[plot]).unwrap().as_deref(), Some(plot));
        db.home_holder_here(owner, day).unwrap();
    }
    db
}

fn away(db: &Storage, before: i64) -> Vec<String> {
    db.homes_away(SHIP, &PLOTS, before).unwrap().into_iter().map(|(plot, _)| plot).collect()
}

/// THE LONGEST AWAY COMES FIRST, ONLY OF THE PLOTS ASKED ABOUT, and a home claimed today is here today.
#[test]
fn the_longest_away_comes_first() {
    let db = ship("order", [100, 90, 110]);
    assert_eq!(away(&db, 111), ["p2", "p1", "p3"]);
    assert_eq!(away(&db, 100), ["p2"], "p1's holder was here on the hundredth day itself");
    assert_eq!(db.homes_away(SHIP, &["p1"], 111).unwrap(), [("p1".to_string(), "did:hum:ann".to_string())]);
    assert!(db.homes_away("mothership-2", &PLOTS, 111).unwrap().is_empty(), "another ship is another row set");
    db.release_plot(SHIP, "did:hum:bea").unwrap();
    db.claim_plot(SHIP, "did:hum:dee", &PLOTS, &PLOTS).unwrap();
    assert_eq!(away(&db, today()), ["p1", "p3"], "Dee, who took p2 today, is here");
    assert_eq!(away(&db, today() + 1).len(), 3, "and tomorrow she was last here yesterday");
}

/// A DAY ON WHICH THE SERVER DID NOT RUN COUNTS FOR NOBODY, whoever is connected is here all the while, and a clock
/// set back leaves nobody's day in the future.
#[test]
fn a_day_the_server_was_off_counts_for_nobody() {
    let db = ship("off", [70, 95, 100]);
    db.home_days_pass(100, &[]).unwrap();
    assert_eq!(away(&db, 71), ["p1"], "the first time only the day is written down");
    db.home_days_pass(101, &["did:hum:bea".to_string()]).unwrap();
    assert_eq!(away(&db, 101), ["p1", "p3"], "Bea is connected, and nobody's days moved from one day to the next");
    // Off for forty days, from the hundred and second to the hundred and forty-first.
    db.home_days_pass(142, &[]).unwrap();
    assert_eq!((away(&db, 110), away(&db, 111)), (vec![], vec!["p1".to_string()]), "Ann was away 31 days when it stopped, and 32 now that it runs again");
    // The clock is set back by a year, so nobody could be away by it for a year.
    db.home_days_pass(50, &[]).unwrap();
    assert_eq!((away(&db, 50).len(), away(&db, 51).len()), (0, 3));
}

/// A HOME FROM BEFORE THE DAY WAS KEPT COUNTS FROM THE DAY THE SERVER FIRST STARTS WITH IT, in the database the code
/// of 2026-10 wrote (tests/fixtures/relay/relay_v0_1456.sql, the BUG-046 rule).
#[test]
fn a_home_from_before_counts_from_the_first_start() {
    let path = humanity_core::test_temp::db("homes_away_prev");
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.execute_batch(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/tests/fixtures/relay/relay_v0_1456.sql"))).expect("the previous code's database loads from its dump");
        conn.execute("INSERT INTO game_plots (world_id, plot_id, owner_did, assigned_at) VALUES (?1, 'p1', 'did:hum:ann', 5)", [SHIP]).unwrap();
    }
    let db = Storage::open(&path).expect("the previous code's database opens");
    assert!(away(&db, today() + 1).is_empty(), "a day nobody wrote down is never long ago");
    db.home_days_pass(200, &[]).unwrap();
    assert_eq!((away(&db, 200).len(), away(&db, 201).len()), (0, 1), "it counts from the first start");
    db.home_days_pass(201, &[]).unwrap();
    assert_eq!(away(&db, 201), ["p1"], "and a later start leaves it");
    db.insert_world_piece(&piece("plot:p1", "did:hum:ann", 4.0)).unwrap();
    assert_eq!(db.load_world_pieces(SHIP).unwrap().len(), 1);
}

/// WHAT STOOD ON A HOME THAT GOES IS PACKED FOR ITS HOLDER, whoever built it: it stands nowhere, the plot's next
/// holder giving the plot back does not touch it, and it goes back up where it is put. Whoever signs in at that very
/// moment keeps their home.
#[test]
fn what_stood_there_is_packed_and_comes_back() {
    let db = ship("packed", [60, 100, 100]);
    let wall = db.insert_world_piece(&piece("plot:p1", "did:hum:ann", 4.0)).unwrap();
    let by_bea = db.insert_world_piece(&piece("plot:p1", "did:hum:bea", 8.0)).unwrap();
    let on_p2 = db.insert_world_piece(&piece("plot:p2", "did:hum:bea", 4.0)).unwrap();
    let standing = |db: &Storage| db.load_world_pieces(SHIP).unwrap().iter().map(|p| p.piece_id).collect::<Vec<_>>();
    let go = |before| db.let_home_go(SHIP, "p1", "plot:p1", "did:hum:ann", "homestead", 30, before).unwrap();

    assert_eq!(go(60), None, "Ann was here on the sixtieth day: she keeps her home");
    assert_eq!((standing(&db), db.home_let_go(SHIP, "did:hum:ann").unwrap()), (vec![wall, by_bea, on_p2], None), "and all that stands on it");
    assert_eq!(go(70), Some(2));
    assert_eq!(db.plot_holder(SHIP, "p1").unwrap(), None, "the plot is free");
    assert_eq!(standing(&db), [on_p2], "what is packed stands nowhere");
    assert_eq!(db.home_let_go(SHIP, "did:hum:ann").unwrap(), Some(LetGo { kind: "homestead".into(), days: 30 }));

    // Dee lives there next, builds, and an admin gives her plot back.
    db.claim_plot(SHIP, "did:hum:dee", &PLOTS, &PLOTS).unwrap();
    db.insert_world_piece(&piece("plot:p1", "did:hum:dee", 4.0)).unwrap();
    assert_eq!(db.delete_world_pieces_in_frame(SHIP, "plot:p1").unwrap(), 1, "only Dee's piece comes down");
    let packed = db.packed_pieces(SHIP, "did:hum:ann").unwrap();
    assert_eq!(packed.iter().map(|p| (p.piece_id, p.frame.as_str())).collect::<Vec<_>>(), [(wall, "plot:p1"), (by_bea, "plot:p1")]);

    let there = StoredPiece { frame: "plot:p3".into(), position: [5.0, 0.0, 11.0], ..packed[0].clone() };
    db.unpack_pieces(std::slice::from_ref(&there)).unwrap();
    let back = db.load_world_pieces(SHIP).unwrap().into_iter().find(|p| p.piece_id == wall).expect("the wall stands again");
    assert_eq!(back, there, "where it is put");
    assert_eq!(db.packed_pieces(SHIP, "did:hum:ann").unwrap().len(), 1, "the other one is packed still");
    db.home_found(SHIP, "did:hum:ann").unwrap();
    assert_eq!(db.home_let_go(SHIP, "did:hum:ann").unwrap(), None);
}

/// AN ERASED ACCOUNT LEAVES NOTHING OF IT: the day, that the home went, and what was packed for it, whoever built it.
/// The person's own export has all of it first.
#[test]
fn an_erase_takes_the_day_and_what_was_packed() {
    let db = Storage::open_temp("homes_away_erase");
    let (cara, dev) = ("c0ffee01", "c0ffee02"); // hex keys, held under their DIDs
    let (caras, devs) = (crate::relay::storage::plot_owner_id(cara), crate::relay::storage::plot_owner_id(dev));
    db.register_name("Cara", cara).unwrap();
    db.claim_plot(SHIP, &caras, &PLOTS, &PLOTS).unwrap();
    db.home_holder_here(&caras, 60).unwrap();
    assert_eq!(db.export_account(cara, "Cara")["ship_plots"][0]["last_here_day"], 60, "her export says what is kept of her");
    db.insert_world_piece(&piece("plot:p1", &caras, 4.0)).unwrap();
    db.insert_world_piece(&piece("plot:p1", &devs, 8.0)).unwrap();
    db.let_home_go(SHIP, "p1", "plot:p1", &caras, "homestead", 30, 70).unwrap().expect("it goes");
    let export = db.export_account(cara, "Cara");
    assert_eq!(export["homes_let_go"], serde_json::json!([{ "world_id": SHIP, "kind": "homestead", "days": 30 }]));
    assert_eq!((export["world_pieces"].as_array().map(|p| p.len()), &export["world_pieces"][0]["packed"]), (Some(1), &serde_json::json!(1)));
    // Dev is told his piece is packed, and nothing of for whom.
    let devs_export = db.export_account(dev, "Dev").to_string();
    assert!(devs_export.contains("\"packed\":1") && !devs_export.contains(&caras), "{devs_export}");
    assert!(db.erase_left_rows(cara));

    let receipt = db.delete_account(cara, "Cara");
    assert!(receipt.iter().any(|(l, n)| l == "world_pieces" && *n == 2), "both pieces packed for her go: {receipt:?}");
    assert!(db.packed_pieces(SHIP, &caras).unwrap().is_empty() && db.home_let_go(SHIP, &caras).unwrap().is_none());
    assert!(!db.erase_left_rows(cara), "nothing of the account is left");
}
