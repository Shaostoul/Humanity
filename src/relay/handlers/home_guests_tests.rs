//! A home open to friends or to everybody (home_guests.rs), and a knock at one that is not (home_knocks.rs), on the shipped
//! ship and a relay with a database.
use super::*;
use crate::relay::handlers::friend_passes::test_pass;
use crate::relay::handlers::home_doors::LEAVE_S;
use crate::relay::handlers::home_knocks;
use crate::relay::handlers::home_plots::home_answer;
use crate::relay::relay::RelayMessage;
use crate::relay::storage::{now_millis, Storage};
use glam::Vec3;
use humanity_core::build_permission::HomeGuests;
use humanity_core::test_clock::ManualClock;
use humanity_ship::starts::{HomeRefusal, HOME_GUESTS, KNOCK, KNOCK_AGAIN_S, LET_IN, LET_IN_FOR_S, MOVE_HOME};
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

    /// `key` is in the world with their home at `plot`.
    async fn at_home(&self, key: &str, plot: &str) {
        self.lives_at(key, plot).await;
        let me = self.joins(key).await;
        self.state.game_world.write().await.entities.get_mut(&me).expect("in the world").components["home_plot"] = json!({ "id": plot });
    }

    /// `player` stands on the street before the home on `plot`.
    async fn stands_before(&self, player: u64, plot: &str) {
        let mut world = self.state.game_world.write().await;
        let p = world.ship_plots.plot(plot).expect("a home of the ship");
        let at = world.outside_of(plot, Vec3::from(p.origin) + Vec3::from(p.size) * 0.5);
        world.entities.get_mut(&player).expect("in the world").position = at;
    }

    async fn knocks(&self, key: &str, plot: &str) {
        self.clock.advance(Duration::from_millis(250));
        home_knocks::knock(&self.state, key, &json!({ "type": KNOCK, "plot": plot })).await;
    }

    async fn lets_in(&self, key: &str, by: &str) {
        self.clock.advance(Duration::from_millis(250));
        home_knocks::let_in(&self.state, key, &json!({ "type": LET_IN, "by": by })).await;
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

/// A KNOCK reaches the person who lives there, once, and tells whoever knocked nothing. When she opens, he may come in for an
/// hour; nobody else may, and she opens to nobody who did not knock.
#[tokio::test]
async fn a_knock_is_heard_inside_and_never_answered_by_the_server() {
    let mut r = Relay::new("knock");
    let (ann, bo, cy) = ("a11ce0", "b0b0b0", "c1c1c1");
    r.at_home(ann, ANNS).await;
    let (guest, other) = (r.joins(bo).await, r.joins(cy).await);
    r.state.game_world.write().await.entities.get_mut(&guest).expect("in the world").components["name"] = json!("Bo");

    r.stands_before(guest, NEXT).await;
    r.knocks(bo, ANNS).await;
    assert!(r.told(ann, KNOCK).is_empty(), "from the other end of the ring");
    r.stands_before(guest, ANNS).await;
    r.lets_in(ann, bo).await;
    assert!(r.told(bo, LET_IN).is_empty() && r.shut(guest, ANNS, false, 0.0).await, "he has not knocked");
    r.knocks(bo, ANNS).await;
    let mut heard = Vec::new();
    while let Ok(m) = r.rx.try_recv() {
        if let RelayMessage::GameTo { to, message } = m {
            heard.push((HashSet::clone(&to), serde_json::from_str::<serde_json::Value>(message.trim_start_matches("__game__:")).expect("a game message")));
        }
    }
    assert_eq!(heard, vec![(HashSet::from([ann.to_string()]), json!({ "type": KNOCK, "by": bo, "name": "Bo" }))], "she is told, and he nothing");
    r.knocks(bo, ANNS).await;
    assert!(r.told(ann, KNOCK).is_empty(), "not again within the minute");
    assert!(r.shut(guest, ANNS, false, 0.0).await, "a knock opens nothing");

    r.lets_in(cy, bo).await;
    r.lets_in(ann, cy).await;
    assert!(r.shut(guest, ANNS, false, 0.0).await && r.shut(other, ANNS, false, 0.0).await, "nor does anybody else, or for anybody else");
    r.lets_in(ann, bo).await;
    assert_eq!(r.told(bo, LET_IN), vec![json!({ "type": LET_IN, "plot": ANNS, "for_s": LET_IN_FOR_S })]);
    assert!(!r.shut(guest, ANNS, false, 0.0).await && r.shut(other, ANNS, false, 0.0).await, "he may come in, and only he");

    r.stands_before(other, NEXT).await;
    r.knocks(cy, NEXT).await;
    assert!(r.rx.try_recv().is_err(), "nobody lives there, and he is told nothing of it");
}

/// The hour of whoever was let in after a knock ends, with a minute to go; and the next knock goes after a minute.
#[test]
fn an_hour_after_a_knock_is_an_hour() {
    let db = Storage::open_temp("knock_hour");
    let mut world = GameWorld::new();
    let ship = world.ship_plots.ship_id.clone();
    db.claim_plot(&ship, &plot_owner_id("a11ce0"), &[ANNS], &[ANNS]).expect("the database answers");
    let at = world.default_spawn_position();
    let bo = world.spawn_player("b0b0b0", at);
    let p = world.ship_plots.plot(ANNS).expect("a home of the ship");
    let garden = Vec3::from(p.origin) + Vec3::new(p.size.0 * 0.5, 1.7, p.size.2 * 0.5);

    let now = relay_now_s();
    assert!(world.home_doors.knock(bo, ANNS, now - LET_IN_FOR_S - 1.0));
    assert!(!world.home_doors.knock(bo, NEXT, now - LET_IN_FOR_S), "at whichever door");
    assert!(world.home_doors.opens_after_knock(bo, ANNS, "a11ce0", now - LET_IN_FOR_S));
    world.reread_let_in(bo, garden.to_array(), &db);
    assert_eq!(world.shut_home(bo, garden, true, now), None, "a minute to go");
    assert!(world.shut_home(bo, garden, false, now).is_some(), "and not to come back in");
    assert!(world.home_doors.knock(bo, ANNS, now - LET_IN_FOR_S + KNOCK_AGAIN_S), "he may knock again");
    assert!(!world.home_doors.opens_after_knock(bo, ANNS, "a11ce0", now), "which she has to hear in time");
}
