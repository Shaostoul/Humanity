//! A home open to friends or to everybody (home_guests.rs), on the shipped ship and a relay with a database.
use super::*;
use crate::relay::handlers::friend_passes::test_pass;
use crate::relay::handlers::home_doors::LEAVE_S;
use crate::relay::handlers::home_plots::home_answer;
use crate::relay::relay::RelayMessage;
use crate::relay::storage::{now_millis, Storage};
use glam::Vec3;
use humanity_core::build_permission::HomeGuests;
use humanity_core::test_clock::ManualClock;
use humanity_ship::starts::{HomeRefusal, HOME_GUESTS, MOVE_HOME};
use serde_json::json;
use std::time::Duration;

const ANNS: &str = "r0-32-0";
const NEXT: &str = "r0-46-0";

/// A person with a key that signs: the seed it is made from, and the key.
fn person(n: u8) -> (Vec<u8>, String) {
    let seed = vec![n; 32];
    let signs = humanity_protocol::pq_crypto::derive_dilithium_seed(&seed);
    (seed, hex::encode(humanity_protocol::pq_crypto::DilithiumKeypair::from_seed(&signs).public_key()))
}

struct Relay {
    state: Arc<RelayState>,
    clock: Arc<ManualClock>,
    rx: tokio::sync::broadcast::Receiver<RelayMessage>,
}

impl Relay {
    fn new(tag: &str) -> Relay {
        let state = Arc::new(RelayState::new(Storage::open_temp(&format!("home_guests_{tag}"))));
        let clock = ManualClock::new();
        assert!(state.perception_clock.set(clock.clone()).is_ok(), "a new relay has no test clock yet");
        let rx = state.broadcast_tx.subscribe();
        Relay { state, clock, rx }
    }

    /// `key` lives at `plot`, and has for longer than the wait between two moves.
    async fn lives_at(&self, key: &str, plot: &str) {
        let ship = self.state.game_world.read().await.ship_plots.ship_id.clone();
        let got = self.state.db.claim_plot(&ship, &plot_owner_id(key), &[plot], &[plot]).expect("the database answers");
        assert_eq!(got.as_deref(), Some(plot));
    }

    async fn joins(&self, key: &str) -> u64 {
        let mut world = self.state.game_world.write().await;
        let at = world.default_spawn_position();
        world.spawn_player(key, at)
    }

    /// `key` says who may come into their home; what the server then says of it.
    async fn opens(&self, key: &str, who: &str) -> Result<Option<HomeGuests>, HomeRefusal> {
        self.clock.advance(Duration::from_millis(250));
        let a = home_answer(&self.state, key, HOME_GUESTS, &json!({ "type": HOME_GUESTS, "who": who })).await.expect("an answer");
        a.refused.map_or(Ok(a.guests), Err)
    }

    /// `key` asks with these passes, each with whose it is.
    async fn asks(&self, key: &str, passes: &[(&str, &str)]) {
        self.clock.advance(Duration::from_millis(250));
        let passes: Vec<_> = passes.iter().map(|(key, pass)| json!({ "key": key, "pass": pass })).collect();
        friends_homes(&self.state, key, &json!({ "type": FRIENDS_HOMES, "passes": passes })).await;
    }

    /// The messages of `kind` sent to `key` since the last look (which forgets everybody's).
    fn told(&mut self, key: &str, kind: &str) -> Vec<serde_json::Value> {
        let mut told = Vec::new();
        while let Ok(m) = self.rx.try_recv() {
            let RelayMessage::GameTo { to, message } = m else { continue };
            let v: serde_json::Value = serde_json::from_str(message.trim_start_matches("__game__:")).expect("a game message");
            if to.contains(key) && v["type"] == kind {
                told.push(v);
            }
        }
        told
    }

    /// Whether the gate of home `plot` is shut to `player`, who comes from outside, or who is `inside` it, `later`
    /// seconds from now.
    async fn shut(&self, player: u64, plot: &str, inside: bool, later: f64) -> bool {
        let world = self.state.game_world.read().await;
        let p = world.ship_plots.plot(plot).expect("a home of the ship");
        let garden = Vec3::from(p.origin) + Vec3::new(p.size.0 * 0.5, 1.7, p.size.2 * 0.5);
        world.shut_home(player, garden, inside, relay_now_s() + later).is_some()
    }
}

/// EVERYBODY: her door opens for whoever is in the world, who are told which home, by its plot alone; it shuts the
/// same way, with a minute to go for whoever is inside; and it is shut to begin with, and to a person with no home.
#[tokio::test]
async fn a_home_open_to_everybody_lets_strangers_in_and_says_which_it_is() {
    let mut r = Relay::new("everybody");
    let (ann, bo) = ("a11ce0", "b0b0b0");
    r.lives_at(ann, ANNS).await;
    let guest = r.joins(bo).await;
    assert!(r.shut(guest, ANNS, false, 0.0).await, "every home starts shut");
    assert_eq!(r.opens(bo, "everybody").await, Ok(None), "Bo has none to open");
    assert_eq!(r.opens(ann, "anybody").await, Err(HomeRefusal::Again), "no such word");
    assert!(r.told(bo, OPEN_HOMES).is_empty(), "nothing opened yet");

    assert_eq!(r.opens(ann, "everybody").await, Ok(Some(HomeGuests::Everybody)));
    assert_eq!(r.told(bo, OPEN_HOMES), vec![json!({ "type": OPEN_HOMES, "open": [ANNS], "shut": [] })], "where, and not whose");
    assert!(!r.shut(guest, ANNS, false, 0.0).await, "Bo may walk in");
    assert_eq!(r.opens(ann, "everybody").await, Ok(Some(HomeGuests::Everybody)));
    assert!(r.told(bo, OPEN_HOMES).is_empty(), "nothing changed, so nobody is told");

    assert_eq!(r.opens(ann, "nobody").await, Ok(Some(HomeGuests::Nobody)));
    assert_eq!(r.told(bo, OPEN_HOMES), vec![json!({ "type": OPEN_HOMES, "open": [], "shut": [ANNS] })]);
    assert!(r.shut(guest, ANNS, false, 0.0).await, "nobody comes in any more");
    assert!(!r.shut(guest, ANNS, true, LEAVE_S - 1.0).await, "whoever is inside has a minute");
    assert!(r.shut(guest, ANNS, true, LEAVE_S + 1.0).await, "and no more");
}

/// FRIENDS: whoever holds a pass of hers that still stands may come in, is told where by the pass's number, and is told
/// again when she moves house or shuts her door; nobody else hears of it, with or without somebody else's pass.
#[tokio::test]
async fn a_home_open_to_friends_opens_only_for_the_pass_its_person_gave() {
    let mut r = Relay::new("friends");
    let ((ann_seed, ann), (bo_seed, bo), (_, cy)) = (person(61), person(62), person(63));
    r.lives_at(&ann, ANNS).await;
    let (friend, stranger) = (r.joins(&bo).await, r.joins(&cy).await);
    let (pass, serial) = test_pass(&r.state, &ann_seed, &ann, &bo);
    let (other, other_serial) = test_pass(&r.state, &bo_seed, &bo, &cy);
    let answer = |serial: &str, plot: Option<&str>| {
        let homes: Vec<_> = plot.iter().map(|p| json!({ "serial": serial, "plot": p })).collect();
        vec![json!({ "type": FRIENDS_HOMES, "asked": [serial], "homes": homes })]
    };

    r.asks(&bo, &[(&ann, &pass)]).await;
    assert_eq!(r.told(&bo, FRIENDS_HOMES), answer(&serial, None), "her home is shut");
    assert_eq!(r.opens(&ann, "friends").await, Ok(Some(HomeGuests::Friends)));
    assert!(r.told(&cy, OPEN_HOMES).is_empty(), "nobody is told that it is open to friends");

    r.asks(&bo, &[(&ann, &pass)]).await;
    assert_eq!(r.told(&bo, FRIENDS_HOMES), answer(&serial, Some(ANNS)));
    assert!(!r.shut(friend, ANNS, false, 0.0).await, "her friend walks in");
    r.asks(&cy, &[(&ann, &pass)]).await;
    assert_eq!(r.told(&cy, FRIENDS_HOMES), answer(&serial, None), "a pass made out to Bo is no use to Cy");
    r.asks(&cy, &[(&ann, &other)]).await;
    assert_eq!(r.told(&cy, FRIENDS_HOMES), answer(&other_serial, None), "nor is Bo's pass for Ann's door");
    assert!(r.shut(stranger, ANNS, false, 0.0).await, "Cy stays outside");

    let raw = json!({ "type": MOVE_HOME, "plot": NEXT });
    let long_ago = now_millis() as i64 - 3_600_000;
    r.state.db.with_conn(|c| c.execute("UPDATE game_plots SET assigned_at = ?1", [long_ago])).expect("the database answers");
    r.clock.advance(Duration::from_millis(250));
    let moved = home_answer(&r.state, &ann, MOVE_HOME, &raw).await.expect("an answer");
    assert!(moved.moved, "{moved:?}");
    assert_eq!(moved.guests, Some(HomeGuests::Friends), "her choice moves with her");
    assert_eq!(r.told(&bo, FRIENDS_HOMES), answer(&serial, Some(NEXT)), "Bo is told where");
    assert!(!r.shut(friend, NEXT, false, 0.0).await && r.shut(friend, ANNS, false, 0.0).await, "there, and no longer here");

    assert_eq!(r.opens(&ann, "nobody").await, Ok(Some(HomeGuests::Nobody)));
    assert_eq!(r.told(&bo, FRIENDS_HOMES), answer(&serial, None));
    assert!(r.shut(friend, NEXT, false, 0.0).await && !r.shut(friend, NEXT, true, 1.0).await, "shut, with a minute to go");
}

/// A pass that was taken back (an unfollow, a block) opens nothing, though the home is open to friends.
#[tokio::test]
async fn a_pass_taken_back_opens_no_door() {
    let mut r = Relay::new("taken_back");
    let ((ann_seed, ann), (_, bo)) = (person(64), person(65));
    r.lives_at(&ann, ANNS).await;
    let friend = r.joins(&bo).await;
    let (pass, serial) = test_pass(&r.state, &ann_seed, &ann, &bo);
    r.opens(&ann, "friends").await.expect("she has a home");
    r.state.db.withdraw_friend_cert(&ann, &serial, 20_000).expect("the database answers");
    r.asks(&bo, &[(&ann, &pass)]).await;
    assert_eq!(r.told(&bo, FRIENDS_HOMES), vec![json!({ "type": FRIENDS_HOMES, "asked": [serial], "homes": [] })]);
    assert!(r.shut(friend, ANNS, false, 0.0).await);
}
