//! Where a house stands on its plot, as its person's app says it (home_houses.rs), on the shipped ship and a relay with a database.
use super::*;
use crate::relay::handlers::home_guests::doors_changed;
use crate::relay::handlers::move_check::relay_now_s;
use crate::relay::storage::Storage;
use glam::Vec3;
use humanity_core::test_clock::ManualClock;
use humanity_ship::indoors::MOST_BOXES;
use humanity_ship::starts::HOUSE;
use serde_json::json;

const ANNS: &str = "r0-32-0";
const NEXT: &str = "r0-46-0";

struct Relay {
    state: Arc<RelayState>,
    clock: Arc<ManualClock>,
}

impl Relay {
    fn on(db: Storage) -> Relay {
        let state = Arc::new(RelayState::new(db));
        let clock = ManualClock::new();
        assert!(state.perception_clock.set(clock.clone()).is_ok(), "a new relay has no test clock yet");
        Relay { state, clock }
    }

    async fn joins(&self, key: &str, home: Option<&str>) -> u64 {
        let mut world = self.state.game_world.write().await;
        let at = world.default_spawn_position();
        let me = world.spawn_player(key, at);
        let home = home.map(|plot| world.ship_plots.plot(plot).cloned().expect("a home of the ship"));
        world.set_home_plot(me, home.as_ref());
        // As every join does.
        doors_changed(&self.state, &mut world, None);
        me
    }

    async fn holds(&self, key: &str, plot: &str) {
        let ship = self.state.game_world.read().await.ship_plots.ship_id.clone();
        let got = self.state.db.claim_plot(&ship, &plot_owner_id(key), &[plot], &[plot]).expect("the database answers");
        assert_eq!(got.as_deref(), Some(plot));
    }

    async fn says(&self, key: &str, boxes: serde_json::Value) {
        self.clock.advance(std::time::Duration::from_millis(250));
        house(&self.state, key, &json!({ "type": HOUSE, "boxes": boxes })).await;
    }

    /// Which of the two are shut to `who`: the spot (5, 5) of `plot`, in its front garden, and a room of the home everybody sees there.
    async fn shut(&self, who: u64, plot: &str) -> (bool, bool) {
        let world = self.state.game_world.read().await;
        let corner = Vec3::from(world.ship_plots.plot(plot).expect("a home of the ship").origin);
        let shut = |at: Vec3| world.shut_home(who, at, false, relay_now_s()).is_some();
        (shut(corner + Vec3::new(5.0, 1.7, 5.0)), shut(world.spots(plot).room))
    }
}

const PLAIN: (bool, bool) = (false, true);
const HERS: (bool, bool) = (true, false);

/// THE LINE IS WHERE HER HOUSE STANDS, not where the home dealt to her plot does, once her app has said so: for everybody, and no less while
/// she is away or after the server starts anew. It goes with the home: on her next plot, and on her old one, the plain home's line holds.
#[tokio::test]
async fn the_line_is_where_her_own_house_stands() {
    let file = humanity_core::test_temp::db("home_houses");
    let open = || Storage::open(&file).expect("the database opens");
    let r = Relay::on(open());
    let (ann, bo) = ("a11ce0", "b0b0b0");
    r.holds(ann, ANNS).await;
    let guest = r.joins(bo, None).await;
    assert_eq!(r.shut(guest, ANNS).await, PLAIN, "she has said nothing yet");
    r.joins(ann, Some(ANNS)).await;
    r.says(ann, json!([[2.0, 2.0, 12.0, 12.0]])).await;
    assert_eq!(r.shut(guest, ANNS).await, HERS);
    assert_eq!(r.shut(guest, NEXT).await, PLAIN, "on her plot alone");

    r.state.game_world.write().await.despawn_player(ann);
    r.joins("c1c1c1", None).await;
    assert_eq!(r.shut(guest, ANNS).await, HERS, "nobody can tell from it that she left");

    let again = Relay::on(open());
    let guest = again.joins(bo, None).await;
    assert_eq!(again.shut(guest, ANNS).await, HERS, "the server started anew");
    again.joins(ann, Some(ANNS)).await;
    again.says(ann, json!([])).await;
    assert_eq!(again.shut(guest, ANNS).await, (false, false), "she took her house down");
    again.says(ann, json!([[2.0, 2.0, 12.0, 12.0]])).await;

    let ship = again.state.game_world.read().await.ship_plots.ship_id.clone();
    let moved = again.state.db.move_plot(&ship, &plot_owner_id(ann), NEXT, |p| format!("plot:{p}"), |p| p.clone(), i64::MAX, 0).expect("the database answers");
    assert!(matches!(moved, crate::relay::storage::PlotMove::Moved { .. }), "{moved:?}");
    again.joins("d2d2d2", None).await;
    assert_eq!((again.shut(guest, ANNS).await, again.shut(guest, NEXT).await), (PLAIN, PLAIN), "until her app says how it stands on the next plot");

    // Given up, it goes from the database too.
    again.state.db.release_plot(&ship, &plot_owner_id(ann)).expect("the database answers");
    assert_eq!(again.state.db.house_of(&ship, &plot_owner_id(ann)).unwrap(), None);
    let left: i64 = again.state.db.with_conn(|c| c.query_row("SELECT COUNT(*) FROM game_houses", [], |row| row.get(0))).unwrap();
    assert_eq!(left, 0);
}

/// ONLY WHOSE HOME IT IS SAYS WHERE ITS HOUSE STANDS, and only a house that is on the plot: not somebody who shares it, nobody without a
/// home, and nothing that is no house.
#[tokio::test]
async fn nobody_else_moves_the_line_and_nothing_but_a_house_does() {
    let r = Relay::on(Storage::open_temp("home_houses_whose"));
    let (ann, bo, cy) = ("a11ce0", "b0b0b0", "c1c1c1");
    r.holds(ann, ANNS).await;
    let guest = r.joins(bo, None).await;
    // Cy shares Ann's home: theirs in the world, hers in the book.
    r.joins(cy, Some(ANNS)).await;
    r.joins(ann, Some(ANNS)).await;
    let house = json!([[2.0, 2.0, 12.0, 12.0]]);
    r.says(bo, house.clone()).await;
    r.says(cy, house.clone()).await;
    assert_eq!(r.shut(guest, ANNS).await, PLAIN);
    for (bad, why) in [
        (json!([[2.0, 2.0, 400.0, 12.0]]), "past the plot's edge"),
        (json!([[12.0, 2.0, 2.0, 12.0]]), "inside out"),
        (json!([[2.0, 2.0, 12.0]]), "three numbers"),
        (json!("everything"), "no boxes"),
        (json!(null), "nothing"),
        (json!(vec![[2.0, 2.0, 12.0, 12.0]; MOST_BOXES + 1]), "too many"),
    ] {
        r.says(ann, bad).await;
        assert_eq!(r.shut(guest, ANNS).await, PLAIN, "{why}");
    }
    r.says(ann, house).await;
    assert_eq!(r.shut(guest, ANNS).await, HERS);
}
