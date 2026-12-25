//! The app's sending of an open home (open_rooms.rs) to the relay's own routes, on this machine's loopback address.
use super::*;
use crate::relay::home_copies::{keep, show, unpack};
use crate::relay::relay::RelayState;
use crate::relay::storage::{plot_owner_id, Storage};
use axum::routing::{get, post};
use humanity_core::build_permission::HomeGuests;
use humanity_core::test_clock::ManualClock;
use humanity_ship::machines::HouseholdMachines;
use humanity_ship::ship_structure::HomeDesign;
use humanity_systems::persistence::SavedHome;
use std::sync::Arc;

const PLOT: &str = "r0-32-0";

/// A homestead whose garden wall is `wide` metres long: a home that is another when the number is.
fn home(wide: f32) -> Option<HomeCopy> {
    let mut design = HomeDesign::built_in("homestead").expect("the homestead");
    design.body.walls[0].b.0 += wide;
    HomeCopy::of("My home", "homestead", &SavedHome { design, machines: HouseholdMachines::default() }, &[]).ok()
}

/// Wait for the look that is under way, and say what came of it.
fn ends(rooms: &mut OpenRooms, now: Instant) -> Went {
    let until = Instant::now() + Duration::from_secs(60);
    loop {
        if let (_, Some(went)) = rooms.due(now) {
            return went;
        }
        assert!(Instant::now() < until, "the copy neither went nor failed");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// A HOME IS SENT WHEN IT IS NOT WHAT WENT LAST: at once when it opens, looked at once a minute and sent again only once it
/// changed; one the server does not take is tried again; and after the door was shut it goes again, for the server let go of it.
#[test]
fn my_open_home_goes_to_the_server_when_it_changed() {
    let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().unwrap();
    let relay = Arc::new(RelayState::new(Storage::open_temp("open_rooms")));
    let clock = ManualClock::new();
    assert!(relay.perception_clock.set(clock.clone()).is_ok());
    relay.upload_tokens.try_write().expect("nobody holds the tokens").insert("tok".into(), "ann".into());
    let app = axum::Router::new().route(PATH, post(keep)).route(&format!("{PATH}/{{plot}}"), get(show)).with_state(relay.clone());
    let listener = rt.block_on(tokio::net::TcpListener::bind("127.0.0.1:0")).unwrap();
    let to = To { server: format!("http://{}", listener.local_addr().unwrap()), token: "tok".into(), plot: PLOT.into() };
    rt.spawn(async move { drop(axum::serve(listener, app).await) });
    let ship = rt.block_on(async { relay.game_world.read().await.ship_plots.ship_id.clone() });
    let owner = plot_owner_id("ann");
    relay.db.claim_plot(&ship, &owner, &[PLOT], &[PLOT]).unwrap();
    let kept = || relay.db.home_copy(&ship, PLOT).unwrap().map(|b| unpack(&b).expect("a home").design.body.walls[0].b.0);
    let wide = |by: f32| home(by).unwrap().design.body.walls[0].b.0;

    let mut now = Instant::now();
    let mut rooms = OpenRooms::default();
    let mut look = |rooms: &mut OpenRooms, by: f32| {
        now += EVERY;
        clock.advance(EVERY);
        assert_eq!(rooms.due(now), (true, None), "a minute later it is looked at");
        rooms.look(to.clone(), now, move || home(by));
        let went = ends(rooms, now);
        assert_eq!(rooms.due(now), (false, None), "and not again in the same minute");
        went
    };
    assert_eq!(look(&mut rooms, 0.0), Went::Not, "the server knows of no open home of hers");
    relay.db.set_home_guests(&ship, &owner, HomeGuests::Everybody).unwrap();
    assert!(matches!(look(&mut rooms, 0.0), Went::Kept(_)), "so it is tried again");
    assert_eq!(kept(), Some(wide(0.0)));
    assert_eq!(look(&mut rooms, 0.0), Went::Same);
    assert!(matches!(look(&mut rooms, 0.5), Went::Kept(_)), "a wall was moved");
    assert_eq!(kept(), Some(wide(0.5)));

    relay.db.set_home_guests(&ship, &owner, HomeGuests::Nobody).unwrap();
    rooms.shut();
    assert_eq!(kept(), None);
    relay.db.set_home_guests(&ship, &owner, HomeGuests::Everybody).unwrap();
    assert!(matches!(look(&mut rooms, 0.5), Went::Kept(_)), "opened again, the same home goes again");
    assert_eq!(kept(), Some(wide(0.5)));

    // Whoever is signed in there and near it gets the same home; once it is shut, nobody does.
    relay.upload_tokens.try_write().expect("nobody holds the tokens").insert("tim's".into(), "tim".into());
    let visitor = To { token: "tim's".into(), ..to.clone() };
    let theirs = fetch(&visitor).expect("an open home");
    assert_eq!((theirs.design.body.walls[0].b.0, theirs.name.as_str()), (wide(0.5), ""), "nameless");
    assert!(fetch(&To { token: "nobody's".into(), ..to.clone() }).is_err());
    // Later each time, or it is refused for being too soon.
    clock.advance(EVERY);
    assert!(fetch(&To { plot: "r0-33-0".into(), ..visitor.clone() }).is_err(), "no such open home");
    clock.advance(EVERY);
    assert!(fetch(&visitor).is_ok());
    relay.db.set_home_guests(&ship, &owner, HomeGuests::Nobody).unwrap();
    clock.advance(EVERY);
    assert!(fetch(&visitor).is_err(), "shut");

    // A home that cannot be copied, and a server that is not there.
    now += EVERY;
    rooms.look(to.clone(), now, || None);
    assert_eq!(ends(&mut rooms, now), Went::Not);
    now += EVERY;
    rooms.look(To { token: "nobody's".into(), ..to }, now, || home(1.0));
    assert_eq!(ends(&mut rooms, now), Went::Not);
}
