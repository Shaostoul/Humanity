//! The copy of an open home (home_copies.rs), through its two routes and a relay with a database.
use super::*;
use crate::relay::storage::{now_millis, PlotMove, Storage};
use humanity_core::build_permission::HomeGuests;
use humanity_core::test_clock::ManualClock;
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

    async fn sees(&self, name: &str, plot: &str) -> Result<HomeCopy, StatusCode> {
        self.clock.advance(Duration::from_millis(ASK_EVERY_MS));
        let answer = show(State(self.state.clone()), Self::token(name), Path(plot.to_string())).await.map_err(|(status, _)| status)?;
        assert_eq!(answer.headers()[header::CACHE_CONTROL], "no-store");
        let bytes = axum::body::to_bytes(answer.into_body(), MOST_PACKED).await.expect("a whole answer");
        Ok(unpack(&bytes).expect("what the server keeps reads back"))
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

/// WHAT COMES IS NOT TRUSTED: nobody without a session is answered, nothing that is no home is kept, what would unpack to more
/// than a home may be is refused, and nobody sends twice in a moment.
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
#[test]
fn a_home_packs_to_a_tenth() {
    let copy = home("", 400);
    let (plain, packed) = (copy.to_bytes().len(), pack(&copy).len());
    assert!(packed * 5 < plain && packed < MOST_PACKED / 4, "{plain} bytes pack to {packed}");
    assert_eq!(unpack(&pack(&copy)).expect("it reads back").to_bytes(), copy.to_bytes());
}
