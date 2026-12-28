//! The app's sending of an open home (net/open_rooms.rs) to the relay's own routes, on this machine's loopback address.
use super::*;
use crate::net::keys::IdentityKeys;
use crate::net::open_rooms::{OpenRooms, EVERY, NONE};
use crate::relay::home_copies::{forget, keep, show};
use crate::relay::relay::RelayState;
use crate::relay::storage::{plot_owner_id, Storage};
use axum::routing::{get, post};
use humanity_core::test_clock::ManualClock;
use humanity_protocol::home_seal::{self, PATH};
use humanity_ship::machines::HouseholdMachines;
use humanity_ship::ship_structure::HomeDesign;
use humanity_systems::persistence::SavedHome;
use std::sync::Arc;
use std::time::Duration;

const PLOT: &str = "r0-32-0";

/// A homestead whose garden wall is `wide` metres long: a home that is another when the number is.
fn home(wide: f32) -> Option<HomeCopy> {
    let mut design = HomeDesign::built_in("homestead").expect("the homestead");
    design.body.walls[0].b.0 += wide;
    HomeCopy::of("My home", "homestead", &SavedHome { design, machines: HouseholdMachines::default() }, &[]).ok()
}

/// That home as it is sent.
fn packed(wide: f32) -> Option<Vec<u8>> {
    home(wide).map(|home| pack(&home))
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

/// A relay on this machine where Ann holds the home on [`PLOT`], its clock, and where her app sends that home's copy.
fn relay(tag: &str) -> (tokio::runtime::Runtime, Arc<RelayState>, Arc<ManualClock>, To) {
    let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().unwrap();
    let relay = Arc::new(RelayState::new(Storage::open_temp(tag)));
    let clock = ManualClock::new();
    assert!(relay.perception_clock.set(clock.clone()).is_ok());
    relay.upload_tokens.try_write().expect("nobody holds the tokens").insert("tok".into(), "ann".into());
    let app = axum::Router::new().route(PATH, post(keep).delete(forget)).route(&format!("{PATH}/{{plot}}"), get(show)).with_state(relay.clone());
    let listener = rt.block_on(tokio::net::TcpListener::bind("127.0.0.1:0")).unwrap();
    let to = To { server: format!("http://{}", listener.local_addr().unwrap()), token: "tok".into(), plot: PLOT.into() };
    rt.spawn(async move { drop(axum::serve(listener, app).await) });
    let ship = rt.block_on(async { relay.game_world.read().await.ship_plots.ship_id.clone() });
    relay.db.claim_plot(&ship, &plot_owner_id("ann"), &[PLOT], &[PLOT]).unwrap();
    (rt, relay, clock, to)
}

/// A HOME OPEN TO FRIENDS GOES SEALED TO THEM: the friend at its gate opens it and sees the home as it stands, somebody it is not sealed
/// to does not, even with the server's help, nor does the friend take it for another person's. Sealed anew each time, it goes again only
/// when the home or those who may come in are others, or an hour later; once nobody is left the server has none; and once it is open to
/// everybody it goes at once and as it is.
/// Seen red 2026-12-25 with the friends' keys left out of what counts as a change: "one more may come in".
#[test]
fn a_home_open_to_friends_goes_sealed_to_them() {
    let (rt, relay, clock, to) = relay("open_rooms_sealed");
    let ship = rt.block_on(async { relay.game_world.read().await.ship_plots.ship_id.clone() });
    let owner = plot_owner_id("ann");
    relay.db.set_home_guests(&ship, &owner, HomeGuests::Friends).unwrap();
    let [ann, bo, cy] = [1u8, 2, 3].map(|n| IdentityKeys::from_seed(&[n; 32]).expect("32 bytes"));
    let key = |who: &IdentityKeys| who.kyber_keypair().unwrap().public_key();
    let by = |people: &[&IdentityKeys]| Seen::By { keys: people.iter().map(|p| key(p)).collect(), me: ann.clone() };
    let wide = |by: f32| home(by).unwrap().design.body.walls[0].b.0;

    let mut now = Instant::now();
    let mut rooms = OpenRooms::default();
    let mut look = |rooms: &mut OpenRooms, seen: Seen, by: f32| {
        now += EVERY;
        clock.advance(EVERY);
        rooms.look(to.clone(), seen, now, move || packed(by));
        ends(rooms, now)
    };
    assert!(matches!(look(&mut rooms, by(&[&bo]), 0.0), Went::Kept(_)));
    let kept = relay.db.home_copy(&ship, PLOT, true).unwrap().expect("the server has it");
    assert!(home_seal::is_sealed(&kept) && unpack(&kept).is_err(), "and cannot read it");
    assert_eq!(look(&mut rooms, by(&[&bo]), 0.0), Went::Same);

    // Bo stands in the world and was let in; so was Cy, whom Ann did not seal it to.
    for who in ["bo", "cy"] {
        relay.upload_tokens.try_write().expect("nobody holds the tokens").insert(format!("{who}'s"), who.into());
        let mut world = relay.game_world.try_write().expect("nobody holds the world");
        let at = world.default_spawn_position();
        let player = world.spawn_player(who, at);
        world.home_doors.change().lets_friend_in(player, PLOT, "ann", "a pass", crate::relay::handlers::move_check::relay_now_s());
    }
    let asks = |who: &str, me: &IdentityKeys, whose: &IdentityKeys| {
        clock.advance(EVERY);
        let visitor = To { token: format!("{who}'s"), ..to.clone() };
        rooms_of(&visitor, &Whose::Theirs { person: whose.public_key_hex(), me: me.clone() }).map(|home| home.design.body.walls[0].b.0)
    };
    assert_eq!(asks("bo", &bo, &ann), Ok(wide(0.0)));
    assert!(asks("cy", &cy, &ann).unwrap_err().contains("not sealed to you"));
    assert!(asks("bo", &bo, &cy).is_err(), "Ann's, shown as Cy's");
    assert!(matches!(look(&mut rooms, by(&[&bo, &cy]), 0.0), Went::Kept(_)), "one more may come in");
    assert_eq!(asks("cy", &cy, &ann), Ok(wide(0.0)));
    assert!(matches!(look(&mut rooms, by(&[&cy]), 0.0), Went::Kept(_)), "and one fewer");
    assert!(asks("bo", &bo, &ann).is_err());
    let has = || relay.db.home_copy(&ship, PLOT, true).unwrap().is_some();
    assert!(has() && matches!(look(&mut rooms, Seen::ByNobody, 0.0), Went::Kept(NONE)) && !has(), "nobody is left, and the server has none");
    assert!(matches!(look(&mut rooms, by(&[&cy]), 0.0), Went::Kept(_)) && has());

    relay.db.set_home_guests(&ship, &owner, HomeGuests::Everybody).unwrap();
    rooms.shut();
    assert!(matches!(look(&mut rooms, Seen::ByEverybody, 0.0), Went::Kept(_)));
    let open = rooms_of(&To { token: "bo's".into(), ..to.clone() }, &Whose::OpenToAll).expect("open to everybody");
    assert_eq!(open.design.body.walls[0].b.0, wide(0.0));
    clock.advance(EVERY);
    assert!(asks("bo", &bo, &ann).is_err(), "not sealed, it is not taken for a friend's own word");
}

/// A HOME IS SENT WHEN IT IS NOT WHAT WENT LAST: at once when it opens, looked at once a minute and sent again only once it
/// changed; one the server does not take is tried again; and after the door was shut it goes again, for the server let go of it.
/// Seen red 2026-12-25 with ten hours between two sendings: "sent again within the hour".
#[test]
fn my_open_home_goes_to_the_server_when_it_changed() {
    let (rt, relay, clock, to) = relay("open_rooms");
    let ship = rt.block_on(async { relay.game_world.read().await.ship_plots.ship_id.clone() });
    let owner = plot_owner_id("ann");
    let kept = || relay.db.home_copy(&ship, PLOT, false).unwrap().map(|b| unpack(&b).expect("a home").design.body.walls[0].b.0);
    let wide = |by: f32| home(by).unwrap().design.body.walls[0].b.0;

    let mut now = Instant::now();
    let mut rooms = OpenRooms::default();
    let all = || Seen::ByEverybody;
    let mut look = |rooms: &mut OpenRooms, by: f32| {
        now += EVERY;
        clock.advance(EVERY);
        assert_eq!(rooms.due(now), (true, None), "a minute later it is looked at");
        rooms.look(to.clone(), all(), now, move || packed(by));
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
    // The server lost it, and the app has not heard: within the hour it is there again.
    relay.db.forget_home_copy(&ship, &owner).unwrap();
    let again = (0..61).position(|_| look(&mut rooms, 0.5) != Went::Same).expect("sent again within the hour");
    assert!((50..=60).contains(&again) && kept() == Some(wide(0.5)), "after {again} minutes");

    relay.db.set_home_guests(&ship, &owner, HomeGuests::Nobody).unwrap();
    rooms.shut();
    assert_eq!(kept(), None);
    relay.db.set_home_guests(&ship, &owner, HomeGuests::Everybody).unwrap();
    assert!(matches!(look(&mut rooms, 0.5), Went::Kept(_)), "opened again, the same home goes again");
    assert_eq!(kept(), Some(wide(0.5)));

    // Whoever is signed in there and near it gets the same home; once it is shut, nobody does.
    relay.upload_tokens.try_write().expect("nobody holds the tokens").insert("tim's".into(), "tim".into());
    let visitor = To { token: "tim's".into(), ..to.clone() };
    let fetch = |to: &To| rooms_of(to, &Whose::OpenToAll);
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

    // What the server has is not known once one did not go, though it may have come there: the same home goes again.
    relay.db.set_home_guests(&ship, &owner, HomeGuests::Everybody).unwrap();
    rooms.shut();
    assert!(matches!(look(&mut rooms, 0.5), Went::Kept(_)));
    now += EVERY;
    rooms.look(To { token: "nobody's".into(), ..to.clone() }, all(), now, || packed(1.0));
    assert_eq!(ends(&mut rooms, now), Went::Not);
    now += EVERY;
    clock.advance(EVERY);
    rooms.look(to.clone(), all(), now, || packed(0.5));
    assert!(matches!(ends(&mut rooms, now), Went::Kept(_)), "not taken for the one it had");

    // A home that cannot be copied, and a server that is not there.
    now += EVERY;
    rooms.look(to.clone(), all(), now, || None);
    assert_eq!(ends(&mut rooms, now), Went::Not);
    now += EVERY;
    rooms.look(To { token: "nobody's".into(), ..to }, all(), now, || packed(1.0));
    assert_eq!(ends(&mut rooms, now), Went::Not);
}
