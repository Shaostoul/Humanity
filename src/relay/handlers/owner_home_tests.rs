//! The server owner's own home while homes are not open (owner_home.rs), over the answers their app and the website get.

use std::sync::Arc;
use std::time::Duration;

use humanity_core::test_clock::ManualClock;
use humanity_ship::starts::{HomeAnswer, HomeRefusal, CHOOSE_HOME, GIVE_HOME_BACK, HOME_REQUEST, OWN_HOME};
use serde_json::json;

use super::*;
use crate::relay::handlers::home_plots::home_answer;
use crate::relay::storage::NewPiece;

const OWNER: &str = "0a0a0a21";
const SOMEBODY: &str = "0a0a0a22";
const AN_ADMIN: &str = "0a0a0a23";

/// A new relay whose homes are not open, as they ship, with an owner.
fn relay(tag: &str) -> (Arc<RelayState>, Arc<ManualClock>) {
    let state = Arc::new(RelayState::new(Storage::open_temp(&format!("owner_home_{tag}"))));
    let clock = ManualClock::new();
    assert!(state.perception_clock.set(clock.clone()).is_ok(), "a new relay has no test clock yet");
    assert!(state.db.claim_owner(OWNER, 0).expect("a new server takes its owner"));
    state.db.set_role(AN_ADMIN, "admin").unwrap();
    state.db.set_state(Rules::KEY, "{}").unwrap(); // the rules as they ship: a test's database opens homes
    assert!(!Rules::load(&state.db).open, "homes ship closed");
    (state, clock)
}

async fn ask(state: &Arc<RelayState>, clock: &ManualClock, key: &str, kind: &str) -> HomeAnswer {
    clock.advance(Duration::from_millis(250)); // past the 200 ms limit
    home_answer(state, key, kind, &json!({ "type": kind, "start": "homestead" })).await.expect("an answer")
}

/// THE OWNER HAS A HOME WITH ONE ASK, AND NOBODY ELSE DOES: the one they are told of beforehand, the nearest that is free, held for
/// nobody and not kept aside; held for them from then on. To somebody else, an admin too, nothing of it is offered, and asking changes nothing.
#[tokio::test]
async fn the_owner_takes_a_home_while_homes_stay_closed_for_everybody_else() {
    let (state, clock) = relay("take");
    let (ship, homes) = {
        let w = state.game_world.read().await;
        let (all, back) = (w.plot_ids_of_kind("homestead"), kept_back(&w, &Rules::load(&state.db)));
        assert!(back.contains_key(all[0]), "home 1 is kept aside as it ships");
        (w.ship_plots.ship_id.clone(), all.into_iter().filter(|id| !back.contains_key(*id)).map(str::to_string).collect::<Vec<_>>())
    };
    // Of those not kept aside the first is held for somebody, and the second lived in.
    state.db.claim_plot(&ship, &plot_owner_id("bb01"), &[&homes[1]], &[&homes[1]]).unwrap();
    keep(&state.db, vec![HeldFor { home: homes[0].clone(), person: SOMEBODY.into() }]).unwrap();

    for key in [SOMEBODY, AN_ADMIN] {
        let before = ask(&state, &clock, key, HOME_REQUEST).await;
        assert_eq!((before.owner, before.own_home), (false, None), "{key}");
        let after = ask(&state, &clock, key, OWN_HOME).await;
        assert_eq!((after.chose, after.plot), (false, None), "{key} is given nothing");
    }
    let before = ask(&state, &clock, OWNER, HOME_REQUEST).await;
    let told = before.own_home.expect("the owner is told which home it would be");
    assert_eq!((before.owner, before.plot, before.open, told.id.as_str()), (true, None, Some(false), homes[2].as_str()));
    // Closed for the owner too but for the button.
    assert_eq!(ask(&state, &clock, OWNER, CHOOSE_HOME).await.refused, Some(HomeRefusal::NotOpen));

    let got = ask(&state, &clock, OWNER, OWN_HOME).await;
    assert_eq!((got.chose, got.refused, got.plot.as_ref(), got.own_home), (true, None, Some(&told), None));
    assert_eq!(got.away_days, 0, "kept for them however long they stay away");
    let rules = Rules::load(&state.db);
    assert!(rules.away_days > 0, "a home that is not held may go");
    assert!(!rules.open && rules.held.iter().any(|h| h.owner() == plot_owner_id(OWNER) && h.home == told.id), "held for them: {:?}", rules.held);
    assert_eq!(rules.held.len(), 2, "and what was held for somebody else still is");
    // Again: they have one.
    let again = ask(&state, &clock, OWNER, OWN_HOME).await;
    assert_eq!((again.chose, again.plot.as_ref()), (false, Some(&told)));
    assert_eq!(ask(&state, &clock, AN_ADMIN, CHOOSE_HOME).await.refused, Some(HomeRefusal::NotOpen), "closed for everybody else");
}

/// GIVEN BACK, IT IS ANYBODY'S: no longer theirs nor held for them, nothing stands on it, and what stood there stands on their next home. Nobody
/// but the owner can, so an account that took over somebody's page cannot empty their home this way.
#[tokio::test]
async fn the_owner_gives_the_home_back_and_keeps_what_was_built() {
    let (state, clock) = relay("give_back");
    let home = ask(&state, &clock, OWNER, OWN_HOME).await.plot.expect("a home").id;
    let ship = state.game_world.read().await.ship_plots.ship_id.clone();
    let frame = shared_build::plot_frame_id(&home);
    let piece = NewPiece {
        world_id: ship.clone(), frame: frame.clone(), blueprint_id: "wood_foundation".into(), position: [6.0, 0.0, 20.0], rotation: [0.0, 0.0, 0.0, 1.0],
        scale: [4.0, 0.2, 4.0], owner_did: plot_owner_id(OWNER), placed_at_ms: 1,
    };
    let piece = state.db.insert_world_piece(&piece).unwrap();
    shared_build::load_pieces(&mut *state.game_world.write().await, &state.db);
    let stands = || async { state.game_world.read().await.pieces.pieces_in(&frame).iter().map(|p| p.piece_id).collect::<Vec<_>>() };
    assert_eq!(stands().await, [piece]);

    let gone = ask(&state, &clock, OWNER, GIVE_HOME_BACK).await;
    assert_eq!((gone.gave_back, gone.plot, gone.went, gone.refused), (true, None, None, None));
    assert_eq!(gone.own_home.map(|h| h.id), Some(home.clone()), "and it can be taken again");
    assert!(Rules::load(&state.db).held.is_empty() && stands().await.is_empty());
    assert_eq!(state.db.plot_holder(&ship, &home).unwrap(), None);
    assert!(!ask(&state, &clock, OWNER, GIVE_HOME_BACK).await.gave_back, "there is none to give back");

    assert!(ask(&state, &clock, OWNER, OWN_HOME).await.chose);
    assert_eq!(stands().await, [piece], "what they built stands on their next home");

    // Somebody else with a home keeps it.
    state.db.claim_plot(&ship, &plot_owner_id(SOMEBODY), &["r0-20-1"], &["r0-20-1"]).unwrap();
    let kept = ask(&state, &clock, SOMEBODY, GIVE_HOME_BACK).await;
    assert!(!kept.gave_back && !kept.owner);
    assert!(state.db.held_by(&ship, &plot_owner_id(SOMEBODY)).unwrap().is_some());
}
