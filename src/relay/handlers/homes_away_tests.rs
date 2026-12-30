//! A full ship and the homes of people who stay away (homes_away.rs), on the shipped ship and a database of its own.
//! The same over real connections: relay/features.rs `a_home_of_somebody_away_goes_and_their_things_come_back`.

use std::sync::Arc;

use super::*;
use crate::relay::handlers::home_plots::home_answer;
use crate::relay::storage::NewPiece;
use humanity_ship::starts::HomeRefusal;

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

/// `key` picks the first home there is for them, if any, and their game joins the shared world (msg_handlers.rs `handle_game_join`): the plot
/// they have, and what they are told of a home that went.
fn joins(state: &RelayState, world: &mut GameWorld, key: &str) -> (Option<String>, Option<HomeWent>) {
    let mut join = JoinHome { ship_hash: Some(world.ship_plots.ship_hash.clone()), ..Default::default() };
    before_join(state, world, key, &mut join);
    let plot = picks_and_joins(world, &state.db, key, &join).plot.map(|p| p.id);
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
    assert_eq!(to_be_had(&world, &state.db, "c0ffee02"), [("homestead".to_string(), 2)], "two could be had by asking");
    assert_eq!(joins(&state, &mut world, "c0ffee02").0, Some(plots[2].clone()), "the one away longest");
    assert!(holds(1), "one home for one person");
    assert_eq!(joins(&state, &mut world, "c0ffee03").0, Some(plots[1].clone()));
    assert_eq!(joins(&state, &mut world, "c0ffee04"), (None, None), "thirty days is not more than thirty: a guest");
    assert!(holds(3));
    assert_eq!(to_be_had(&world, &state.db, "c0ffee04"), [("homestead".to_string(), 0)]);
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
/// round with the home, and is told once. The day they were last here is no matter, nor what the old plot was called, nor whether it
/// was on a ship of another name this server had before; and a piece past the new plot's edge is kept for them, told, and stands nowhere.
#[tokio::test]
async fn a_plot_that_left_the_ship_gives_its_things_to_the_next_home() {
    let state = Arc::new(RelayState::new(Storage::open_temp("homes_away_h_left")));
    let mut world = state.game_world.write().await;
    let ship = world.ship_plots.ship_id.clone();
    // Two rows a ship without these plots kept: an odd one, whose home stood turned half round, and an even one.
    // And one named as plots were before the ring had a grid, 55 m wide where a home's plot is 34 m now.
    for (key, was, old, at, past) in [
        ("ab000001", ship.as_str(), "r0-935-0", [6.0_f32, 20.0], None),
        ("ab000002", ship.as_str(), "r0-934-0", [6.0, 20.0], None),
        ("ab000003", ship.as_str(), "p3", [6.0, 20.0], Some(48.0)),
        ("ab000004", "mothership-1", "p4", [6.0, 20.0], Some(48.0)),
    ] {
        assert!(world.ship_plots.plot(old).is_none());
        let owner = plot_owner_id(key);
        state.db.claim_plot(was, &owner, &[old], &[old]).unwrap();
        let put = |owner_did: String, x: f32| {
            let piece = NewPiece {
                world_id: was.to_string(), frame: shared_build::plot_frame_id(old), blueprint_id: "wood_foundation".into(), position: [x, 0.0, at[1]], rotation: [0.0, 0.0, 0.0, 1.0],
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

/// A home's letter on the map of its ring.
fn letter(m: &humanity_ship::home_cells::RingMap, id: &str) -> u8 {
    let key = humanity_ship::home_cells::PlotKey::of(id).unwrap();
    m.kinds.as_bytes()[(key.row * m.cols + key.column(m.cols).unwrap()) as usize]
}

/// The number of the home on `plot`. Every home of a ring counts, open or not, so the second open one need not be home 2.
fn number(world: &GameWorld, plot: &str) -> u32 {
    world.ship_plots.number(plot).unwrap_or_else(|| panic!("{plot} has no number"))
}

/// HOME NUMBER 1 IS THE NEAREST TO THE FIRST TOWN HALL, AND A HOME HELD FOR SOMEBODY GOES TO NOBODY ELSE: not to whoever joins first, not to
/// one who picks it on the map, and not to anybody on a full ship while its holder is away for a year. The map shows it as lived in
/// to the others and free to them, and their first home here is that one. Let go, anybody may have it.
#[tokio::test]
async fn a_held_home_goes_to_its_person_and_to_nobody_else() {
    let state = Arc::new(RelayState::new(Storage::open_temp("homes_held")));
    let clock = humanity_core::test_clock::ManualClock::new();
    assert!(state.perception_clock.set(clock.clone()).is_ok(), "a new relay has no test clock yet");
    let (first, second, ship, homes) = {
        let w = state.game_world.read().await;
        let of = |name: &str| w.ship_plots.home_named(name).map(|(_, _, plot)| plot.to_string());
        let ids = w.plot_ids_of_kind("homestead");
        assert_eq!(of("1").as_deref(), Some(ids[0]));
        let first_ring: Vec<u32> = ids.iter().filter(|id| id.starts_with("r0-")).map(|id| number(&w, id)).collect();
        assert!(first_ring.len() > 6 && first_ring.windows(2).all(|n| n[0] < n[1]), "homes are given in the order of their numbers: {first_ring:?}");
        (ids[0].to_string(), ids[1].to_string(), w.ship_plots.ship_id.clone(), homes_for(&w, &state.db, "homestead", "").len())
    };
    // The website's map is made anew when it is next asked for.
    let map = |state: Arc<RelayState>, key: &'static str| {
        let clock = clock.clone();
        async move {
            clock.advance(Duration::from_millis(250));
            let v = home_answer(&state, key, "game_home_request", &serde_json::json!({ "type": "game_home_request", "ring": 0 })).await.expect("an answer");
            v.map.expect("the ring's map")
        }
    };
    const MINE: &str = "0a0a0a01";
    let hold = |home: &str| Rules::change(&state.db, &serde_json::from_value(serde_json::json!({ "held": [{ "home": home, "person": plot_owner_id(MINE) }] })).unwrap()).unwrap();
    hold("1");
    let (taken, free) = (humanity_ship::home_cells::TAKEN, humanity_ship::home_cells::FREE);
    assert_eq!((letter(&map(state.clone(), "bb000001").await, &first), letter(&map(state.clone(), MINE).await, &first)), (taken, free));
    {
        let mut world = state.game_world.write().await;
        assert_eq!(to_be_had(&world, &state.db, "bb000001")[0].1 as usize, homes - 1, "one is not to be had");
        assert_eq!(joins(&state, &mut world, "bb000001").0.as_ref(), Some(&second), "the first to join gets the second on the list");
    }
    clock.advance(Duration::from_millis(250));
    let pick = serde_json::json!({ "type": "game_move_home", "plot": first });
    let picked = home_answer(&state, "bb000001", "game_move_home", &pick).await.expect("an answer");
    assert_eq!((picked.moved, picked.refused), (false, Some(humanity_ship::starts::HomeRefusal::Taken)), "nobody else moves onto it");
    {
        let mut world = state.game_world.write().await;
        assert_eq!(joins(&state, &mut world, MINE).0.as_ref(), Some(&first), "it is theirs");
        // Every other home is lived in, and they are away a year.
        for (n, plot) in world.plot_ids_of_kind("homestead").into_iter().enumerate().skip(2) {
            state.db.claim_plot(&ship, &plot_owner_id(&holder(n)), &[plot], &[plot]).unwrap();
        }
        state.db.home_holder_here(&plot_owner_id(MINE), today() - 365).unwrap();
        assert_eq!(joins(&state, &mut world, "bb000002").0, None, "a guest on a full ship");
        assert_eq!(state.db.plot_holder(&ship, &first).unwrap(), Some(plot_owner_id(MINE)));
        // Held for nobody any more, it goes the way of the others.
        Rules::change(&state.db, &serde_json::from_value(serde_json::json!({ "held": [] })).unwrap()).unwrap();
        assert_eq!(joins(&state, &mut world, "bb000002").0.as_ref(), Some(&first));
    }
}

/// A HOME WHOSE NUMBER IS KEPT ASIDE GOES TO NOBODY, by a join, a choice or on a full ship, and the map says it is a prize, on every ring and
/// whether or not anybody can live there yet; held for a person it is theirs. One nobody is ever given is held for nobody either.
/// (Seen red with `aside` left out of `kept_back`.)
#[tokio::test]
async fn a_number_kept_aside_goes_to_nobody_until_it_is_given() {
    use humanity_ship::home_cells::{FREE, NEVER, PRIZE, SHUT, TAKEN};
    let state = Arc::new(RelayState::new(Storage::open_temp("homes_aside")));
    let clock = humanity_core::test_clock::ManualClock::new();
    assert!(state.perception_clock.set(clock.clone()).is_ok(), "a new relay has no test clock yet");
    let (first, second, third, fourth, homes, far, theirs, n) = {
        let w = state.game_world.read().await;
        let ids = w.plot_ids_of_kind("homestead");
        let of = |name: &str| w.ship_plots.home_named(name).unwrap().2.to_string();
        (ids[0].to_string(), ids[1].to_string(), ids[2].to_string(), ids[3].to_string(), ids.len(), of("420"), of("ring 2, home 420"), [2, 3].map(|k| number(&w, ids[k])))
    };
    const FRIEND: &str = "0a0a0a02";
    let set = |rules: serde_json::Value| Rules::change(&state.db, &serde_json::from_value(rules).unwrap()).unwrap();
    // 420 may be no open home here: it is kept aside all the same, for the day it opens.
    set(serde_json::json!({ "aside": [1, n[0], 420], "never": [n[1]] }));
    let ask = |key: &'static str, what: serde_json::Value| {
        let (state, clock) = (state.clone(), clock.clone());
        async move {
            clock.advance(Duration::from_millis(250));
            let kind = what["type"].as_str().unwrap().to_string();
            home_answer(&state, key, &kind, &what).await.expect("an answer")
        }
    };
    let map = || serde_json::json!({ "type": "game_home_request", "ring": 0 });
    let seen = ask("bb000001", map()).await.map.expect("the ring's map");
    assert_eq!([&first, &second, &third, &fourth, &far].map(|id| letter(&seen, id)), [PRIZE, FREE, PRIZE, NEVER, PRIZE]);
    let other = ask("bb000001", serde_json::json!({ "type": "game_home_request", "ring": 1 })).await.map.expect("the second ring's map");
    assert_eq!(letter(&other, &theirs), PRIZE, "420 of the second ring too");
    assert!(other.kinds.bytes().any(|k| k == SHUT));
    {
        let mut world = state.game_world.write().await;
        let kept = kept_back(&world, &Rules::load(&state.db));
        let kept = world.plot_ids_of_kind("homestead").into_iter().filter(|id| kept.contains_key(*id)).count();
        assert!(kept >= 3 && to_be_had(&world, &state.db, "bb000001")[0].1 as usize == homes - kept, "{kept} are not to be had");
        assert_eq!(joins(&state, &mut world, "bb000001").0.as_ref(), Some(&second), "the first to join gets the first number that is not aside");
    }
    let picked = ask("bb000001", serde_json::json!({ "type": "game_move_home", "plot": first })).await;
    assert_eq!((picked.moved, picked.refused), (false, Some(humanity_ship::starts::HomeRefusal::Taken)), "nobody moves onto it");
    // Given to a friend, it is their first home, and nobody else's.
    set(serde_json::json!({ "held": [{ "home": n[0].to_string(), "person": plot_owner_id(FRIEND) }, { "home": n[1].to_string(), "person": plot_owner_id("0a0a0a03") }] }));
    let (asked, others) = (ask(FRIEND, map()).await, ask("bb000001", map()).await);
    assert_eq!((asked.held_for_you.as_ref(), &others.held_for_you), (Some(&third), &None), "they are told, and nobody else");
    let (theirs, others) = (asked.map.unwrap(), others.map.unwrap());
    assert_eq!((letter(&theirs, &third), letter(&others, &third), letter(&theirs, &first)), (FREE, TAKEN, PRIZE));
    assert_eq!(held_for(&*state.game_world.read().await, &state.db, &Rules::load(&state.db), "0a0a0a03"), None, "a home nobody is ever given");
    assert_eq!(joins(&state, &mut *state.game_world.write().await, FRIEND).0.as_ref(), Some(&third));
}

/// WHILE HOMES ARE NOT OPEN NOBODY IS GIVEN ONE (2026-12-24, question 20 of docs/design/ship-homes-and-logistics.md), whichever
/// way they ask: by joining, by choosing a kind, by picking one on the map. Nobody away loses theirs for it, and whoever has
/// one keeps it, and moves nowhere. A bunk can be had. Once homes are open, the free one is given.
#[tokio::test]
async fn while_homes_are_not_open_nobody_is_given_one() {
    let (state, plots, ship) = full_ship("not_open", &[(1, 90)]).await;
    state.db.release_plot_by_id(&ship, &plots[5]).unwrap();
    state.game_world.write().await.bunks = 4;
    let open = |on: bool| Rules::change(&state.db, &serde_json::from_value(serde_json::json!({ "open": on })).unwrap()).unwrap();
    open(false);
    {
        let mut world = state.game_world.write().await;
        assert_eq!(joins(&state, &mut world, "c0ffee01"), (None, None));
        let join = JoinHome { ship_hash: Some(world.ship_plots.ship_hash.clone()), ..Default::default() };
        let mut welcome = serde_json::json!({});
        world.assign_home(&state.db, "c0ffee01", &join).add_to_welcome(&mut welcome);
        assert_eq!(welcome, serde_json::json!({ "home_not_open": true, "home_free": { "homestead": 0 } }), "a guest, and why");
        assert_eq!(joins(&state, &mut world, &holder(4)).0, Some(plots[4].clone()), "whoever has one keeps it");
    }
    let ask = |key: String, kind: &'static str, more: serde_json::Value| {
        let state = state.clone();
        async move { home_answer(&state, &key, kind, &more).await.expect("an answer") }
    };
    let a = ask("c0ffee02".into(), "game_choose_home", serde_json::json!({ "start": "homestead" })).await;
    assert_eq!((a.plot, a.chose, a.refused, a.open, a.message.as_str()), (None, false, Some(HomeRefusal::NotOpen), Some(false), "Homes on this server are not open yet."));
    let to_the_free_one = serde_json::json!({ "plot": plots[5] });
    let a = ask("c0ffee03".into(), "game_move_home", to_the_free_one.clone()).await;
    assert_eq!((a.plot, a.moved, a.refused), (None, false, Some(HomeRefusal::NotOpen)));
    let a = ask(holder(4), "game_move_home", to_the_free_one).await;
    assert_eq!((a.plot.map(|p| p.id), a.moved, a.refused), (Some(plots[4].clone()), false, Some(HomeRefusal::NotOpen)));
    let a = ask("c0ffee04".into(), "game_take_bunk", serde_json::json!({})).await;
    assert_eq!((a.refused, a.room.map(|r| r.bunk)), (None, Some(true)));
    assert_eq!(state.db.plot_holder(&ship, &plots[1]).unwrap(), Some(plot_owner_id(&holder(1))), "nobody away loses theirs for it");
    assert_eq!(state.db.plot_holder(&ship, &plots[5]).unwrap(), None);

    open(true);
    assert_eq!(joins(&state, &mut *state.game_world.write().await, "c0ffee01"), (Some(plots[5].clone()), None));
}

/// A HOLD WINS OVER CLOSED HOMES (the Orchestrator, 2026-12-24: "whoever holds a home may take it or move into it at any time, everybody else is
/// refused"): the four people there are, with a hold or without, with a home already or without. (Seen red with homes_for's `rules.open` left out,
/// and with `refusal`'s first two arms the other way round.)
#[tokio::test]
async fn a_hold_wins_while_homes_are_not_open() {
    let state = Arc::new(RelayState::new(Storage::open_temp("homes_hold_wins")));
    let clock = humanity_core::test_clock::ManualClock::new();
    assert!(state.perception_clock.set(clock.clone()).is_ok(), "a new relay has no test clock yet");
    const NEW: &str = "0a0a0a11";
    const SETTLED: &str = "0a0a0a12";
    let ship = state.game_world.read().await.ship_plots.ship_id.clone();
    let homes: Vec<String> = state.game_world.read().await.plot_ids_of_kind("homestead").into_iter().take(8).map(str::to_string).collect();
    let second = number(&*state.game_world.read().await, &homes[1]);
    // Two live here already: one with a hold on another home, one without any.
    for (key, plot) in [(SETTLED, &homes[5]), ("bb000005", &homes[6])] {
        state.db.claim_plot(&ship, &plot_owner_id(key), &[plot], &[plot]).unwrap();
    }
    let rules = serde_json::json!({ "open": false, "map": false, "held": [{ "home": "1", "person": plot_owner_id(NEW) }, { "home": second.to_string(), "person": plot_owner_id(SETTLED) }] });
    Rules::change(&state.db, &serde_json::from_value(rules).unwrap()).unwrap();
    // They came long ago: the wait between two moves is over.
    state.db.with_conn(|c| c.execute("UPDATE game_plots SET assigned_at = 0", [])).unwrap();
    let ask = |key: &'static str, kind: &'static str, plot: &str| {
        let (state, clock, raw) = (state.clone(), clock.clone(), serde_json::json!({ "plot": plot, "ring": 0 }));
        async move {
            clock.advance(Duration::from_millis(250));
            home_answer(&state, key, kind, &raw).await.expect("an answer")
        }
    };
    let not_open = Some(HomeRefusal::NotOpen);

    // No hold: neither the first home nor another, and not the held ones; and no map while it is not shown.
    for plot in [&homes[3], &homes[0]] {
        for key in ["bb000004", "bb000005"] {
            let a = ask(key, "game_move_home", plot).await;
            assert_eq!((a.moved, a.refused, a.held_for_you, a.map), (false, not_open, None, None), "{key}");
        }
    }
    assert_eq!(joins(&state, &mut *state.game_world.write().await, "bb000004").0, None, "nor by joining");

    // A hold and no home yet: that home and no other; by joining, too.
    let a = ask(NEW, "game_move_home", &homes[3]).await;
    assert_eq!((a.moved, a.refused, a.held_for_you.as_ref(), a.starts[0].free), (false, not_open, Some(&homes[0]), 1));
    assert_eq!(letter(&a.map.expect("the map is where they move there"), &homes[0]), humanity_ship::home_cells::FREE);
    assert_eq!(joins(&state, &mut *state.game_world.write().await, NEW).0.as_ref(), Some(&homes[0]));

    // A hold and a home already: they may move into it, and nowhere else.
    let a = ask(SETTLED, "game_move_home", &homes[3]).await;
    assert_eq!((a.moved, a.refused, a.held_for_you.as_ref()), (false, not_open, Some(&homes[1])));
    let a = ask(SETTLED, "game_move_home", &homes[1]).await;
    assert_eq!((a.moved, a.refused, a.held_for_you, a.plot.map(|p| (p.id, p.number))), (true, None, None, Some((homes[1].clone(), Some(second)))));
    assert_eq!(state.db.plot_holder(&ship, &homes[5]).unwrap(), None, "their old one is free");
}

/// OPENING DAY: the first time homes are open their numbers are written down, and a server that starts again on a rebuilt ship reads them; before
/// that day `start_over` lets every home go but the one lived in by the person it is held for, with what stood on each kept for its holder.
#[tokio::test]
async fn before_opening_day_every_home_can_go_and_from_it_the_numbers_stay() {
    // Closed before the server starts: a test's homes are open (Storage::open_temp), and one that starts so writes the numbers down at once.
    let db = Storage::open_temp("homes_opening_day");
    let change = |db: &Storage, v: serde_json::Value| Rules::change(db, &serde_json::from_value(v).unwrap()).unwrap();
    change(&db, serde_json::json!({ "open": false }));
    let state = Arc::new(RelayState::new(db));
    let rules = |v: serde_json::Value| change(&state.db, v);
    let mut world = state.game_world.write().await;
    let second = number(&world, world.plot_ids_of_kind("homestead")[1]);
    rules(serde_json::json!({ "held": [{ "home": "1", "person": plot_owner_id("0a0a0a21") }, { "home": second.to_string(), "person": plot_owner_id("0a0a0a22") }] }));
    let (ship, ids) = (world.ship_plots.ship_id.clone(), world.plot_ids_of_kind("homestead").into_iter().take(6).map(str::to_string).collect::<Vec<_>>());
    // Lived in: home 1 by its own person; the fourth by the person the second is held for; the third by a stranger, with a piece on it; and one on
    // a ship this server had before.
    for (on, key, plot) in [(&ship, "0a0a0a21", ids[0].as_str()), (&ship, "0a0a0a22", &ids[3]), (&ship, "bb000006", &ids[2]), (&"old-ship".to_string(), "bb000007", "p3")] {
        state.db.claim_plot(on, &plot_owner_id(key), &[plot], &[plot]).unwrap();
    }
    let frame = shared_build::plot_frame_id(&ids[2]);
    let piece = NewPiece {
        world_id: ship.clone(), frame: frame.clone(), blueprint_id: "wood_foundation".into(), position: [6.0, 0.0, 20.0], rotation: [0.0, 0.0, 0.0, 1.0],
        scale: [4.0, 0.2, 4.0], owner_did: plot_owner_id("bb000006"), placed_at_ms: 1,
    };
    let piece = state.db.insert_world_piece(&piece).unwrap();
    shared_build::load_pieces(&mut world, &state.db);
    numbers_stay(&mut world, &state.db);
    assert!(!world.ship_plots.rings[0].fixed && state.db.get_state(NUMBERS).unwrap().is_none(), "not while homes are not open");

    assert_eq!(start_over(&state, &mut world).unwrap(), (3, 0));
    assert_eq!(state.db.all_homes().unwrap(), [(ship.clone(), ids[0].clone(), plot_owner_id("0a0a0a21"))]);
    assert_eq!(state.db.packed_pieces(&ship, &plot_owner_id("bb000006")).unwrap().iter().map(|p| p.piece_id).collect::<Vec<_>>(), [piece]);
    assert!(world.pieces.pieces_in(&frame).is_empty(), "nor does it stand for anybody to see");
    assert_eq!(joins(&state, &mut world, "0a0a0a22"), (Some(ids[1].clone()), Some(HomeWent { days: 0, kept: 0 })), "the held one now");
    assert_eq!(joins(&state, &mut world, "bb000006").0, None);

    rules(serde_json::json!({ "open": true }));
    numbers_stay(&mut world, &state.db);
    let text = state.db.get_state(NUMBERS).unwrap().expect("written down");
    let order: Vec<&str> = text.split_whitespace().collect();
    assert!(world.ship_plots.rings.iter().all(|m| m.fixed) && order[0] == ids[0] && order[second as usize - 1] == ids[1], "{:?}", &order[..6]);
    let (home, told) = joins(&state, &mut world, "bb000006");
    assert_eq!((home.is_some(), told), (true, Some(HomeWent { days: 0, kept: 0 })), "and their things are back");

    // The list as it was on a ship that counts them otherwise: the first two homes the other way round.
    let mut order = order;
    order.swap(0, second as usize - 1);
    state.db.set_state(NUMBERS, &order.join(" ")).unwrap();
    drop(world);
    let mut again = GameWorld::new();
    numbers_stay(&mut again, &state.db);
    assert_eq!((again.ship_plots.number(&ids[0]), again.ship_plots.number(&ids[1])), (Some(second), Some(1)));
    assert_eq!(kept_back(&again, &Rules::load(&state.db)).get(&ids[1]), Some(&Back::For(plot_owner_id("0a0a0a21"))), "and a hold goes by them");
}

/// A HOME HELD FOR SOMEBODY IS THEIRS TO PICK, homes open or not: coming in, they are a guest like anybody, who is told that there is one for
/// them, not that homes are closed; to a stranger none is.
#[tokio::test]
async fn whoever_a_home_is_held_for_is_a_guest_until_they_pick_it() {
    let state = Arc::new(RelayState::new(Storage::open_temp("homes_held_guest")));
    let world = state.game_world.read().await;
    let rules = serde_json::json!({ "open": false, "held": [{ "home": "1", "person": plot_owner_id("0a0a0a21") }] });
    Rules::change(&state.db, rules.as_object().unwrap()).unwrap();
    let join = JoinHome { ship_hash: Some(world.ship_plots.ship_hash.clone()), ..Default::default() };
    let comes = |key: &str| {
        let (home, mut welcome) = (world.assign_home(&state.db, key, &join), serde_json::json!({}));
        home.add_to_welcome(&mut welcome);
        (home.plot.map(|p| p.id), welcome)
    };
    let (plot, welcome) = comes("0a0a0a21");
    assert!(plot.is_none() && welcome["home_free"]["homestead"] == 1 && welcome.get("home_not_open").is_none(), "{plot:?} {welcome}");
    let (plot, welcome) = comes("bb000006");
    assert!(plot.is_none() && welcome["home_free"]["homestead"] == 0 && welcome["home_not_open"] == true, "{plot:?} {welcome}");
    let theirs = picks_and_joins(&world, &state.db, "0a0a0a21", &join).plot.expect("the held one");
    assert_eq!(world.ship_plots.number(&theirs.id), Some(1));
}

/// TWO PEOPLE AT THE SAME HOME: the first to claim it has it, the other reads that somebody lives there, and stays a guest. By the floor map
/// and Your home, which ask the same.
#[tokio::test]
async fn the_first_to_claim_a_home_has_it() {
    let state = Arc::new(RelayState::new(Storage::open_temp("homes_same_one")));
    let home = state.game_world.read().await.plot_ids_of_kind("homestead")[2].to_string();
    let raw = serde_json::json!({ "type": "game_move_home", "plot": home });
    let (one, other) = tokio::join!(home_answer(&state, "aa000001", "game_move_home", &raw), home_answer(&state, "aa000002", "game_move_home", &raw));
    let mut said = [one.unwrap(), other.unwrap()].map(|a| (a.chose, a.refused, a.plot.map(|p| p.id)));
    said.sort_by_key(|a| !a.0);
    assert_eq!(said, [(true, None, Some(home)), (false, Some(HomeRefusal::Taken), None)]);
}

/// THAT HOMES MAY STILL BE RESET is said from the start (the operator, 2026-12-28), and what the owner turned off stays off when the server
/// starts again.
#[test]
fn whether_homes_may_still_be_reset_is_kept() {
    let file = Arc::new(humanity_core::test_temp::db("homes_may_reset"));
    let db = Storage::open_sharing(&file);
    assert!(Rules::load(&db).may_reset, "data/server/homes.ron");
    Rules::change(&db, &serde_json::from_value(serde_json::json!({ "may_reset": false })).unwrap()).unwrap();
    drop(db);
    let again = Rules::load(&Storage::open_sharing(&file));
    assert!(!again.may_reset && again.open, "{again:?}");
}

/// A SERVER'S OWNER SETS THE DAYS in the file or in Server Settings, within what the server works with.
#[test]
fn the_days_are_the_owners_to_set() {
    let db = Storage::open_temp("homes_away_rules");
    assert_eq!(Rules::from_file().away_days, 30, "data/server/homes.ron");
    let set = |days: i64| Rules::change(&db, &serde_json::from_value(serde_json::json!({ "away_days": days })).unwrap()).unwrap().away_days;
    assert_eq!((set(60), set(99_999), set(0)), (60, 3650, 0));
    assert_eq!(Rules::load(&db).away_days, 0, "kept");
}
