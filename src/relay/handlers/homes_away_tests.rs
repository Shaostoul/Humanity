//! A full ship and the homes of people who stay away (homes_away.rs), on the shipped ship and a database of its own.
//! The same over real connections: relay/features.rs `a_home_of_somebody_away_goes_and_their_things_come_back`.

use std::sync::Arc;

use super::*;
use crate::relay::handlers::home_plots::home_answer;
use crate::relay::storage::NewPiece;

/// Who holds plot number `n`: a key, hex.
fn holder(n: usize) -> String {
    format!("aa{n:06x}")
}

/// The shipped ship with every home held, everybody here today but the ones in `away`: (plot number, days away).
async fn full_ship(tag: &str, away: &[(usize, i64)]) -> (Arc<RelayState>, Vec<String>, String) {
    let state = Arc::new(RelayState::new(Storage::open_temp(&format!("homes_away_h_{tag}"))));
    let (plots, ship) = {
        let w = state.game_world.read().await;
        // The parks are plots too, and nobody's home.
        (w.plot_ids_of_kind("homestead").into_iter().map(str::to_string).collect::<Vec<_>>(), w.ship_plots.ship_id.clone())
    };
    assert!(plots.len() > 6, "the shipped ship has {} homes", plots.len());
    for (n, plot) in plots.iter().enumerate() {
        state.db.claim_plot(&ship, &plot_owner_id(&holder(n)), &[plot], &[plot]).unwrap();
    }
    for (n, days) in away {
        state.db.home_holder_here(&plot_owner_id(&holder(*n)), today() - days).unwrap();
    }
    (state, plots, ship)
}

/// `key`'s game joins the shared world (msg_handlers.rs `handle_game_join`, the part that gives a home): the plot it
/// gets, and what it is told of a home that went.
fn joins(state: &RelayState, world: &mut GameWorld, key: &str) -> (Option<String>, Option<HomeWent>) {
    let mut join = JoinHome { ship_hash: Some(world.ship_plots.ship_hash.clone()), ..Default::default() };
    before_join(state, world, key, &mut join);
    let plot = world.assign_home(&state.db, key, &join).plot.map(|p| p.id);
    let told = settle(state, world, key, plot.as_deref());
    (plot, told)
}

/// NOBODY LOSES A HOME WHILE ONE IS FREE, AND ON A FULL SHIP THE ONE AWAY LONGEST GOES, one for each person who asks.
/// Thirty days away is not more than thirty. Whoever holds a home asks for nothing by joining.
#[tokio::test]
async fn the_home_away_longest_goes_to_whoever_asks_and_only_on_a_full_ship() {
    let (state, plots, ship) = full_ship("longest", &[(1, 31), (2, 45), (3, 30)]).await;
    let mut world = state.game_world.write().await;
    let holds = |n: usize| state.db.plot_holder(&ship, &plots[n]).unwrap() == Some(plot_owner_id(&holder(n)));
    state.db.release_plot_by_id(&ship, &plots[5]).unwrap();
    assert_eq!(joins(&state, &mut world, "c0ffee01"), (Some(plots[5].clone()), None), "the free home");
    assert!(holds(1) && holds(2), "nobody lost theirs while one was free");
    assert_eq!(joins(&state, &mut world, &holder(4)), (Some(plots[4].clone()), None));
    assert!(holds(2), "whoever has a home asks for none");
    assert_eq!(to_be_had(&world, &state.db), [("homestead".to_string(), 2)], "two could be had by asking");
    assert_eq!(joins(&state, &mut world, "c0ffee02").0, Some(plots[2].clone()), "the one away longest");
    assert!(holds(1), "one home for one person");
    assert_eq!(joins(&state, &mut world, "c0ffee03").0, Some(plots[1].clone()));
    assert_eq!(joins(&state, &mut world, "c0ffee04"), (None, None), "thirty days is not more than thirty: a guest");
    assert!(holds(3));
    assert_eq!(to_be_had(&world, &state.db), [("homestead".to_string(), 0)]);
}

/// WHOEVER STANDS IN THE WORLD, SIGNS IN, OR STAYS CONNECTED KEEPS THEIR HOME, also somebody who hides whether they
/// are here; and 0 days keeps every home for good.
#[tokio::test]
async fn whoever_is_here_keeps_their_home() {
    let (state, _, ship) = full_ship("here", &[(1, 90), (2, 80), (3, 70)]).await;
    let longest_away = |state: &RelayState, w: &GameWorld| away(w, &state.db, "homestead", 30).unwrap().into_iter().map(|(_, owner)| owner).collect::<Vec<_>>();
    let [first, second, third] = [1, 2, 3].map(|n| plot_owner_id(&holder(n)));
    assert_eq!(longest_away(&state, &*state.game_world.read().await), [first.clone(), second.clone(), third.clone()]);
    // The second hides whether they are here, signs in, and stays connected for eighty days.
    state.db.join_server(&holder(2), "Hidden").unwrap();
    state.db.set_hide_presence(&holder(2), true).unwrap();
    crate::relay::handlers::live_conns::note_signed_in(&state, &holder(2), 7).await;
    assert_eq!(longest_away(&state, &*state.game_world.read().await), [first.clone(), third.clone()], "signed in");
    state.db.home_holder_here(&second, today() - 80).unwrap();
    days_pass(&state).await;
    assert_eq!(longest_away(&state, &*state.game_world.read().await), [first, third], "still connected");
    let mut world = state.game_world.write().await;
    world.spawn_player(&holder(1), [80.0, 1.7, 40.0]);
    let kept = |n: usize| state.db.held_by(&ship, &plot_owner_id(&holder(n))).unwrap().is_some();
    let days = |n: u32| Rules::change(&state.db, &serde_json::from_value(serde_json::json!({ "away_days": n })).unwrap()).unwrap();

    days(0);
    assert_eq!((joins(&state, &mut world, "c0ffee01").0, kept(3)), (None, true), "0 days: for good");
    days(30);
    assert!(joins(&state, &mut world, "c0ffee01").0.is_some());
    assert_eq!((kept(1), kept(2), kept(3)), (true, true, false), "one stands in the world, one is connected, one is away");
    assert_eq!(joins(&state, &mut world, "c0ffee02").0, None);
}

/// WHAT STOOD ON A HOME THAT WENT IS KEPT, AND GOES BACK UP when its holder comes back and has one: on another plot,
/// as it stood, whoever built it; here from an even row to an odd one or back, where the home stands turned half round, and they with it. Until then they are told each time that it is kept; once they have a home, once.
#[tokio::test]
async fn whoever_comes_back_finds_their_things() {
    let (state, plots, ship) = full_ship("back", &[(1, 40)]).await;
    let turns = |plot: &String| humanity_ship::home_cells::PlotKey::of(plot).expect("a home's plot").home_turned();
    let new_home = plots.iter().find(|p| turns(p) != turns(&plots[1])).expect("a home that stands the other way round").clone();
    let frame = shared_build::plot_frame_id(&plots[1]);
    let piece = |blueprint: &str, owner: usize, x: f32, scale: [f32; 3]| NewPiece {
        world_id: ship.clone(), frame: frame.clone(), blueprint_id: blueprint.into(), position: [x, 0.0, 20.0], rotation: [0.0, 0.0, 0.0, 1.0], scale, owner_did: plot_owner_id(&holder(owner)), placed_at_ms: 1,
    };
    let foundation = state.db.insert_world_piece(&piece("wood_foundation", 1, 6.0, [4.0, 0.2, 4.0])).unwrap();
    let friends = state.db.insert_world_piece(&piece("wood_foundation", 2, 14.0, [4.0, 0.2, 4.0])).unwrap();
    state.db.insert_world_piece(&piece("no_such_piece", 1, 10.0, [1.0, 1.0, 1.0])).unwrap();
    let mut world = state.game_world.write().await;
    shared_build::load_pieces(&mut world, &state.db);
    let stands = |world: &GameWorld, plot: &str| world.pieces.pieces_in(&shared_build::plot_frame_id(plot)).iter().map(|p| p.piece_id).collect::<Vec<_>>();
    assert_eq!(stands(&world, &plots[1]), [foundation, friends]);

    assert_eq!(joins(&state, &mut world, "c0ffee01"), (Some(plots[1].clone()), None));
    assert!(stands(&world, &plots[1]).is_empty(), "the next household moves in among nobody's walls");
    assert_eq!(joins(&state, &mut world, &holder(1)), (None, Some(HomeWent { days: 30, kept: 3 })), "no home free: told that it went, and that their things are kept");
    assert_eq!(joins(&state, &mut world, &holder(1)).1, Some(HomeWent { days: 30, kept: 3 }), "and again, until they have one");

    state.db.release_plot_by_id(&ship, &new_home).unwrap();
    assert_eq!(joins(&state, &mut world, &holder(1)), (Some(new_home.clone()), Some(HomeWent { days: 30, kept: 1 })), "a home again; what no longer fits stays packed");
    assert_eq!(stands(&world, &new_home), [foundation, friends], "their things stand on it, a friend's too");
    let poses = |world: &GameWorld| world.pieces.pieces_in(&shared_build::plot_frame_id(&new_home)).iter().map(|p| (p.position, p.rotation)).collect::<Vec<_>>();
    let at = poses(&world);
    let (wide, _, deep) = world.ship_plots.plot(&new_home).unwrap().size;
    assert_eq!(at.iter().map(|(p, _)| *p).collect::<Vec<_>>(), [[wide - 6.0, 0.0, deep - 20.0], [wide - 14.0, 0.0, deep - 20.0]], "where they stood in the home, which is turned here");
    assert!(at.iter().all(|(_, turn)| turn[3].abs() < 0.01), "and they with it: {at:?}");
    assert_eq!(joins(&state, &mut world, &holder(1)), (Some(new_home.clone()), None), "told once");
    // The same after the server starts again.
    let mut again = GameWorld::new();
    shared_build::load_pieces(&mut again, &state.db);
    assert_eq!(stands(&again, &new_home), [foundation, friends]);
    assert_eq!(poses(&again), at, "their turn too");
}

/// A HOME WHOSE PLOT LEFT THE SHIP COSTS NOBODY THEIR THINGS (2026-12-24: the ring of 64 cross paths has parks where six homes
/// stood). Its holder has another home at the next join, with what stood on the old one, a friend's piece too and turned
/// round with the home, and is told once. The day they were last here is no matter, nor what the old plot was called; and a
/// piece past the new plot's edge is kept for them, told, and stands nowhere.
#[tokio::test]
async fn a_plot_that_left_the_ship_gives_its_things_to_the_next_home() {
    let state = Arc::new(RelayState::new(Storage::open_temp("homes_away_h_left")));
    let mut world = state.game_world.write().await;
    let ship = world.ship_plots.ship_id.clone();
    // Two rows a ship without these plots kept: an odd one, whose home stood turned half round, and an even one.
    // And one named as plots were before the ring had a grid, 55 m wide where a home's plot is 34 m now.
    for (key, old, at, past) in [("ab000001", "r0-935-0", [6.0_f32, 20.0], None), ("ab000002", "r0-934-0", [6.0, 20.0], None), ("ab000003", "p3", [6.0, 20.0], Some(48.0))] {
        assert!(world.ship_plots.plot(old).is_none());
        let owner = plot_owner_id(key);
        state.db.claim_plot(&ship, &owner, &[old], &[old]).unwrap();
        let put = |owner_did: String, x: f32| {
            let piece = NewPiece {
                world_id: ship.clone(), frame: shared_build::plot_frame_id(old), blueprint_id: "wood_foundation".into(), position: [x, 0.0, at[1]], rotation: [0.0, 0.0, 0.0, 1.0],
                scale: [4.0, 0.2, 4.0], owner_did, placed_at_ms: 1,
            };
            state.db.insert_world_piece(&piece).unwrap()
        };
        let pieces = [put(owner.clone(), at[0]), put(plot_owner_id("ab0000ff"), at[0] + 8.0)];
        let past: Vec<u64> = past.map(|x| put(owner.clone(), x)).into_iter().collect();
        shared_build::load_pieces(&mut world, &state.db);

        let (home, told) = joins(&state, &mut world, key);
        let home = home.expect("a home of this ship");
        assert_eq!(told, Some(HomeWent { days: 0, kept: past.len() as u32 }), "told that the ship changed, and what is kept");
        let stands = world.pieces.pieces_in(&shared_build::plot_frame_id(&home));
        assert_eq!(stands.iter().map(|p| p.piece_id).collect::<Vec<_>>(), pieces, "what stood on {old} stands on {home}");
        let packed: Vec<u64> = state.db.packed_pieces(&ship, &owner).unwrap().iter().map(|p| p.piece_id).collect();
        assert_eq!(packed, past, "what does not fit is kept");
        let turns = |plot: &str| humanity_ship::home_cells::PlotKey::of(plot).is_some_and(|k| k.home_turned());
        let (wide, _, deep) = world.ship_plots.plot(&home).unwrap().size;
        let want = if turns(old) == turns(&home) { [at[0], 0.0, at[1]] } else { [wide - at[0], 0.0, deep - at[1]] };
        assert_eq!(stands[0].position, want, "where it stood in the home");
        assert_eq!(joins(&state, &mut world, key), (Some(home), None), "told once");
    }
}

/// "WHERE YOU LIVE" GIVES A HOME THE SAME WAY, says how long one is kept here, and tells whoever comes back there too.
/// A choice nobody may make frees nothing.
#[tokio::test]
async fn a_choice_frees_one_too_and_says_how_long_a_home_is_kept() {
    let (state, plots, ship) = full_ship("choice", &[(1, 40)]).await;
    let ask = |key: &'static str, start: Option<&'static str>| {
        let state = state.clone();
        async move {
            let raw = start.map_or(serde_json::json!({}), |s| serde_json::json!({ "start": s }));
            home_answer(&state, key, if start.is_some() { humanity_ship::starts::CHOOSE_HOME } else { humanity_ship::starts::HOME_REQUEST }, &raw).await.expect("an answer")
        }
    };
    let asked = ask("c0ffee01", None).await;
    assert_eq!((asked.away_days, asked.starts[0].free, asked.went), (30, 1, None), "one can be had, and the rule is said");
    assert!(!ask("c0ffee02", Some("palace")).await.chose);
    assert_eq!(state.db.plot_holder(&ship, &plots[1]).unwrap(), Some(plot_owner_id(&holder(1))), "a start nobody may choose frees nothing");
    let chose = ask("c0ffee03", Some("homestead")).await;
    assert_eq!((chose.chose, chose.plot.map(|p| p.id)), (true, Some(plots[1].clone())));
    let gone = ask("aa000001", None).await; // holder(1)
    assert_eq!((gone.plot, gone.went), (None, Some(HomeWent { days: 30, kept: 0 })));
    state.db.release_plot_by_id(&ship, &plots[4]).unwrap();
    // The other question has a limit of its own.
    tokio::time::sleep(Duration::from_millis(250)).await;
    let again = ask("aa000001", Some("homestead")).await;
    assert_eq!((again.plot.map(|p| p.id), again.went), (Some(plots[4].clone()), Some(HomeWent { days: 30, kept: 0 })));
    assert_eq!(state.db.home_let_go(&ship, &plot_owner_id("aa000001")).unwrap(), None);
}

/// A SERVER'S OWNER SETS THE DAYS in the file or in Server Settings, within what the server works with.
#[test]
fn the_days_are_the_owners_to_set() {
    let db = Storage::open_temp("homes_away_rules");
    assert_eq!(Rules::load(&db), Rules { away_days: 30 }, "data/server/homes.ron");
    let set = |days: i64| Rules::change(&db, &serde_json::from_value(serde_json::json!({ "away_days": days })).unwrap()).unwrap().away_days;
    assert_eq!((set(60), set(99_999), set(0)), (60, 3650, 0));
    assert_eq!(Rules::load(&db).away_days, 0, "kept");
}
