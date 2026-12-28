//! The copy of an open home (home_copies.rs), through its two routes and a relay with a database.
use super::*;
use crate::relay::storage::{now_millis, PlotMove, Storage};
use humanity_core::build_permission::HomeGuests;
use humanity_core::test_clock::ManualClock;
use humanity_protocol::home_seal::MOST_SENT;
use humanity_ship::machines::{HouseholdMachines, MachineInstance};
use humanity_ship::ship_structure::HomeDesign;
use humanity_systems::persistence::SavedHome;
use std::time::Duration;

const HERS: &str = "r0-32-0";
const NEXT: &str = "r0-46-0";

struct Relay {
    state: Arc<RelayState>,
    clock: Arc<ManualClock>,
}

impl Relay {
    async fn new(tag: &str) -> Relay {
        let state = Arc::new(RelayState::new(Storage::open_temp(&format!("home_copies_{tag}"))));
        let clock = ManualClock::new();
        assert!(state.perception_clock.set(clock.clone()).is_ok(), "a new relay has no test clock yet");
        for name in ["ann", "bo"] {
            state.upload_tokens.write().await.insert(format!("token of {name}"), name.to_string());
        }
        Relay { state, clock }
    }

    async fn ship(&self) -> String {
        self.state.game_world.read().await.ship_plots.ship_id.clone()
    }

    async fn lives_at(&self, name: &str, plot: &str, open_to: HomeGuests) {
        let ship = self.ship().await;
        assert_eq!(self.state.db.claim_plot(&ship, &plot_owner_id(name), &[plot], &[plot]).unwrap().as_deref(), Some(plot));
        self.state.db.set_home_guests(&ship, &plot_owner_id(name), open_to).unwrap();
    }

    fn token(name: &str) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert("X-Upload-Token", format!("token of {name}").parse().unwrap());
        headers
    }

    async fn sends(&self, name: &str, bytes: Vec<u8>) -> StatusCode {
        self.clock.advance(Duration::from_millis(SEND_EVERY_MS));
        self.sends_at_once(name, bytes).await
    }

    async fn sends_at_once(&self, name: &str, bytes: Vec<u8>) -> StatusCode {
        keep(State(self.state.clone()), Self::token(name), bytes.into()).await.map_or_else(|(status, _)| status, |r| r.status())
    }

    async fn gets(&self, name: &str, plot: &str) -> Result<Vec<u8>, StatusCode> {
        self.clock.advance(Duration::from_millis(ASK_EVERY_MS));
        let answer = show(State(self.state.clone()), Self::token(name), Path(plot.to_string())).await.map_err(|(status, _)| status)?;
        assert_eq!(answer.headers()[header::CACHE_CONTROL], "no-store");
        Ok(axum::body::to_bytes(answer.into_body(), MOST_SENT).await.expect("a whole answer").to_vec())
    }

    async fn sees(&self, name: &str, plot: &str) -> Result<HomeCopy, StatusCode> {
        Ok(unpack(&self.gets(name, plot).await?).expect("what the server keeps reads back"))
    }

    /// How many copies the database holds, whoever they are of and whether or not anybody is shown them.
    fn kept(&self) -> i64 {
        self.state.db.with_conn(|c| c.query_row("SELECT COUNT(*) FROM game_home_copies", [], |r| r.get(0))).unwrap()
    }
}

/// A homestead with `chairs` chairs in it, called `name`.
fn home(name: &str, chairs: usize) -> HomeCopy {
    let chair = |n: usize| -> MachineInstance {
        serde_json::from_value(serde_json::json!({ "id": format!("chair_{n}"), "machine": "chair", "room": "", "zone": "home", "offset": [2.0 + n as f32, 0.0, 3.0] })).expect("a machine")
    };
    let machines = HouseholdMachines { instances: (0..chairs).map(chair).collect(), ..Default::default() };
    let home = SavedHome { design: HomeDesign::built_in("homestead").expect("the homestead"), machines };
    HomeCopy::of(name, "homestead", &home, &[]).expect("it can be copied")
}

/// ONLY A HOME OPEN TO EVERYBODY IS SHOWN. Hers is while its door is, to anybody signed in and with no name of a person's in
/// it, changed when she changed it; and the database holds nothing of it from the moment the door shuts, or the home is let go.
/// Seen red 2026-12-25 with its person's name for it left on: "left: ('Ann's place', 1), right: ('', 1)".
#[tokio::test]
async fn an_open_home_is_shown_and_a_shut_one_is_gone() {
    let r = Relay::new("open").await;
    assert_eq!(r.sends("ann", pack(&home("Ann's place", 1))).await, StatusCode::CONFLICT, "she has no home here");
    r.lives_at("ann", HERS, HomeGuests::Nobody).await;
    assert_eq!(r.sends("ann", pack(&home("Ann's place", 1))).await, StatusCode::CONFLICT, "it is open to nobody");
    r.lives_at("ann", HERS, HomeGuests::Friends).await;
    assert_eq!(r.sends("ann", pack(&home("Ann's place", 1))).await, StatusCode::CONFLICT, "nor to everybody");
    assert_eq!((r.kept(), r.sees("bo", HERS).await.err()), (0, Some(StatusCode::NOT_FOUND)));

    r.lives_at("ann", HERS, HomeGuests::Everybody).await;
    assert_eq!(r.sees("bo", HERS).await.err(), Some(StatusCode::NOT_FOUND), "open, and no copy yet");
    assert_eq!(r.sends("ann", pack(&home("Ann's place", 1))).await, StatusCode::NO_CONTENT);
    let seen = r.sees("bo", HERS).await.expect("Bo is shown it");
    assert_eq!((seen.name.as_str(), seen.machines.instances.len()), ("", 1));
    assert_eq!(r.sends("ann", pack(&home("Ann's place", 3))).await, StatusCode::NO_CONTENT);
    assert_eq!(r.sees("bo", HERS).await.expect("the new one").machines.instances.len(), 3);
    assert_eq!(r.kept(), 1, "one copy of a home");

    // Moving house takes it along: what stood on the old plot is not shown there any more.
    let ship = r.ship().await;
    let moved = r.state.db.move_plot(&ship, &plot_owner_id("ann"), NEXT, |p| format!("plot:{p}"), |p| p.clone(), now_millis() as i64 + 1, 0).unwrap();
    assert!(matches!(moved, PlotMove::Moved { .. }), "{moved:?}");
    assert_eq!(r.sees("bo", HERS).await.err(), Some(StatusCode::NOT_FOUND));
    assert!(r.sees("bo", NEXT).await.is_ok());

    r.lives_at("ann", NEXT, HomeGuests::Friends).await;
    assert_eq!((r.kept(), r.sees("bo", NEXT).await.err()), (0, Some(StatusCode::NOT_FOUND)), "shut");
    // Every way a home goes, its copy goes too.
    for way in ["released", "released by its plot", "gone while she was away", "account erased"] {
        r.lives_at("ann", NEXT, HomeGuests::Everybody).await;
        assert_eq!(r.sends("ann", pack(&home("", 2))).await, StatusCode::NO_CONTENT, "{way}");
        let owner = plot_owner_id("ann");
        match way {
            "released" => assert!(r.state.db.release_plot(&ship, &owner).unwrap().is_some()),
            "released by its plot" => assert!(r.state.db.release_plot_by_id(&ship, NEXT).unwrap()),
            "gone while she was away" => assert!(r.state.db.let_home_go(&ship, NEXT, "plot:next", &owner, "homestead", 30, i64::MAX).unwrap().is_some()),
            _ => assert_eq!(r.state.db.with_conn(|c| c.execute("DELETE FROM game_plots WHERE owner_did = ?1", [&owner])).unwrap(), 1),
        }
        assert_eq!(r.kept(), 0, "{way}");
    }
}

/// The bytes of a parcel around `copy` bytes that nobody can open: its shape is all the server asks of it.
fn sealed(copy: usize) -> Vec<u8> {
    let places = [home_seal::MAGIC.as_slice(), &4u16.to_be_bytes(), &[7; 4 * home_seal::PLACE]].concat();
    [places, vec![9; humanity_protocol::pq_crypto::DILITHIUM_SIG_LEN + 16 + copy]].concat()
}

/// A HOME THAT IS NOT OPEN TO EVERYBODY IS KEPT ONLY SEALED, and handed only to somebody in the shared world whom its gate lets in: not to
/// somebody who is signed in and no more, nor to anybody else there, who hear what they would of a home with nothing to show.
/// Seen red 2026-12-25 with the gate not asked: "signed in, and not in the world".
#[tokio::test]
async fn a_sealed_home_goes_only_to_whom_its_gate_lets_in() {
    let r = Relay::new("sealed").await;
    assert_eq!(r.sends("ann", sealed(20)).await, StatusCode::CONFLICT, "she has no home here");
    r.lives_at("ann", HERS, HomeGuests::Friends).await;
    assert_eq!(r.sends("ann", pack(&home("", 1))).await, StatusCode::CONFLICT, "one that anybody can read");
    assert_eq!(r.sends("ann", b"HUMHOME1 and no more".to_vec()).await, StatusCode::BAD_REQUEST);
    assert_eq!(r.sends("ann", sealed(20)).await, StatusCode::NO_CONTENT);

    assert_eq!(r.gets("bo", HERS).await, Err(StatusCode::NOT_FOUND), "signed in, and not in the world");
    let bo = {
        let mut world = r.state.game_world.write().await;
        let at = world.default_spawn_position();
        world.spawn_player("bo", at)
    };
    assert_eq!(r.gets("bo", HERS).await, Err(StatusCode::NOT_FOUND), "nobody let him in");
    r.state.game_world.write().await.home_doors.change().lets_friend_in(bo, HERS, "ann", "a pass", crate::relay::handlers::move_check::relay_now_s());
    assert_eq!(r.gets("bo", HERS).await, Ok(sealed(20)), "as she sent it");
    assert_eq!(r.gets("ann", HERS).await, Err(StatusCode::NOT_FOUND), "she is not there, and has no need of it");
    let ann = plot_owner_id("ann");
    r.state.game_world.write().await.home_doors.change().show_out("bo", &ann, HERS, crate::relay::handlers::move_check::relay_now_s());
    assert_eq!(r.gets("bo", HERS).await, Err(StatusCode::NOT_FOUND), "shown out");

    // It goes whenever she chooses anew who may come in, for it was made for others.
    let ship = r.ship().await;
    r.state.db.set_home_guests(&ship, &ann, HomeGuests::Friends).unwrap();
    assert_eq!(r.kept(), 1, "chosen again, as it was");
    r.state.db.set_home_guests(&ship, &ann, HomeGuests::Nobody).unwrap();
    assert_eq!(r.kept(), 0, "that one was for her friends");
    assert_eq!((r.sends("ann", sealed(20)).await, r.kept()), (StatusCode::NO_CONTENT, 1), "for whoever holds a permit");
    r.state.db.set_home_guests(&ship, &ann, HomeGuests::Everybody).unwrap();
    assert_eq!((r.kept(), r.sends("ann", sealed(20)).await), (0, StatusCode::CONFLICT));

    // Her app says that nobody is left whom it is for. Moving house leaves none that could not be opened there.
    r.state.db.set_home_guests(&ship, &ann, HomeGuests::Friends).unwrap();
    assert_eq!(r.sends("ann", sealed(20)).await, StatusCode::NO_CONTENT);
    assert_eq!(forget(State(r.state.clone()), Relay::token("bo")).await.map(|a| a.status()).ok(), Some(StatusCode::NO_CONTENT));
    assert_eq!(r.kept(), 1, "hers is not his to take back");
    assert_eq!(forget(State(r.state.clone()), Relay::token("ann")).await.map(|a| a.status()).ok(), Some(StatusCode::NO_CONTENT));
    assert_eq!(r.kept(), 0);
    assert_eq!(r.sends("ann", sealed(20)).await, StatusCode::NO_CONTENT);
    let moved = r.state.db.move_plot(&ship, &ann, NEXT, |p| format!("plot:{p}"), |p| p.clone(), now_millis() as i64 + 1, 0).unwrap();
    assert!(matches!(moved, PlotMove::Moved { .. }) && r.kept() == 0, "{moved:?}");
}

/// WHOEVER WAS ONLY LET IN AFTER A KNOCK HEARS NOTHING of a sealed home, not even that there is one.
/// Seen red 2026-12-25 with a knock counted as an invitation: "right: Err(404)".
#[tokio::test]
async fn a_knock_opens_the_gate_and_shows_no_rooms() {
    let r = Relay::new("knocked").await;
    r.lives_at("ann", HERS, HomeGuests::Friends).await;
    assert_eq!(r.sends("ann", sealed(20)).await, StatusCode::NO_CONTENT);
    let now = crate::relay::handlers::move_check::relay_now_s();
    {
        let mut world = r.state.game_world.write().await;
        let at = world.default_spawn_position();
        let bo = world.spawn_player("bo", at);
        assert!(world.home_doors.change().knock(bo, HERS, now), "asked");
        assert!(world.home_doors.change().opens_after_knock(bo, HERS, "ann", now), "let in");
    }
    assert_eq!(r.gets("bo", HERS).await, Err(StatusCode::NOT_FOUND));
    {
        let mut world = r.state.game_world.write().await;
        let bo = world.find_player_entity("bo").expect("Bo is there");
        world.home_doors.change().lets_friend_in(bo, HERS, "ann", "a pass", now);
    }
    assert_eq!(r.gets("bo", HERS).await, Ok(sealed(20)), "a friend as well");
}

/// WHAT COMES IS NOT TRUSTED: nobody without a session is answered, nothing that is no home is kept, what would unpack to more
/// than a home may be is refused, and nobody sends twice in a moment.
/// Seen red 2026-12-25 with no limit on its size: "left: 400, right: 413".
#[tokio::test]
async fn what_is_no_home_is_refused() {
    let r = Relay::new("refused").await;
    r.lives_at("ann", HERS, HomeGuests::Everybody).await;
    let good = pack(&home("", 1));
    assert_eq!(r.sends("cy", good.clone()).await, StatusCode::FORBIDDEN, "nobody we know");
    assert_eq!(r.sees("cy", HERS).await.err(), Some(StatusCode::FORBIDDEN));

    let zeros = miniz_oxide::deflate::compress_to_vec_zlib(&vec![b' '; MOST_BYTES * 8], 9);
    assert!(zeros.len() < MOST_PACKED, "the test's own: it is small enough to be read");
    assert_eq!(r.sends("ann", zeros).await, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(r.sends("ann", vec![0; MOST_PACKED + 1]).await, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(r.sends("ann", b"MZ\x90 not a home".to_vec()).await, StatusCode::BAD_REQUEST);
    assert_eq!(r.sends("ann", good[..good.len() / 2].to_vec()).await, StatusCode::BAD_REQUEST, "half of one");
    assert_eq!(r.kept(), 0);

    assert_eq!(r.sends("ann", good.clone()).await, StatusCode::NO_CONTENT);
    assert_eq!(r.sends_at_once("ann", good).await, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(r.sees("bo", "no such plot").await.err(), Some(StatusCode::NOT_FOUND));
}

/// A furnished home goes over well inside the limit.
/// Seen red 2026-12-25 with nothing packed: "59575 bytes pack to 59591".
#[test]
fn a_home_packs_to_a_tenth() {
    let copy = home("", 400);
    let (plain, packed) = (copy.to_bytes().len(), pack(&copy).len());
    assert!(packed * 5 < plain && packed < MOST_PACKED / 4, "{plain} bytes pack to {packed}");
    assert_eq!(unpack(&pack(&copy)).expect("it reads back").to_bytes(), copy.to_bytes());
}
