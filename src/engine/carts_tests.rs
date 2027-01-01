//! The carts in the game: that one waits for a person and is on time again, and that whoever stands on it goes with it.

use super::*;

fn shipped() -> (Arc<Lowest>, Arc<Moving>) {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let ship = humanity_ship::ring_plots::world_ship(&data).expect("the world ship");
    let halls = Halls::load(&data).expect("halls.ron");
    (ship.lowest.clone().expect("its lowest floor"), Arc::new(Moving::load(&data, &halls).expect("carts.ron and things.ron")))
}

/// A whole half hour that begins on the clock's round.
const START_S: f64 = 1800.0 * 1_000_000.0;

/// SOMEBODY IN ITS WAY: it stops short of them and touches them nowhere, stands as long as they do, and a few minutes after they
/// have gone it is where the clock says again.
#[test]
fn carts_wait_for_whoever_stands_in_their_way() {
    let (low, moving) = shipped();
    let c = &moving.carts;
    let round = Round::of(c, &low, (8, 0), None).expect("home 1's round");
    // In the middle of a long stretch.
    let (stop, next) = round.stops.iter().zip(&round.stops[1..]).max_by(|a, b| (a.1.at_m - a.0.at_m).total_cmp(&(b.1.at_m - b.0.at_m))).expect("two stops");
    let person = round.place((stop.at_m + next.at_m) * 0.5).0;
    let start = START_S + stop.comes_s;
    let mut near = Near::new(c, round.clone(), start);
    let (dt, mut nearest) = (1.0 / 60.0, f32::MAX);
    let mut t = 0.0;
    let mut go = |near: &mut Near, people: &[Vec3], seconds: f64| {
        let end = t + seconds;
        while t < end {
            t += dt;
            near.step(c, people, start + t, dt);
        }
    };
    for _ in 0..300 {
        go(&mut near, &[person], 1.0);
        nearest = nearest.min(near.parts[0].at.distance(person) - c.train[0].long_m * 0.5);
    }
    assert!(near.pace < 1e-6 && near.late_s > 60.0, "it has not waited: {} s late, pace {}", near.late_s, near.pace);
    assert!((PLAYER_RADIUS..2.5).contains(&nearest), "its front came to {nearest} m of them");
    let held = near.parts[0].at;
    go(&mut near, &[person], 5.0);
    assert!(near.parts[0].at.distance(held) < 1e-4, "it creeps");
    let late = near.late_s;
    go(&mut near, &[], late / (f64::from(c.waits.after) - 1.0) + 30.0);
    assert!(near.late_s < 0.1, "{} s late still", near.late_s);
    assert!((near.at.along_m - near.round.at(near.now_s).along_m).abs() < 1e-6);
}

/// A RIDER STAYS WHERE THEY STAND ON IT, all the way round, and is turned as it turns.
#[test]
fn carts_carry_whoever_stands_on_them() {
    let (low, moving) = shipped();
    let c = &moving.carts;
    let (k, ride) = c.train.iter().enumerate().find(|(_, r)| r.rides.is_some()).expect("one to ride on");
    let own = Vec3::new(0.15, ride.rides.unwrap(), -0.3);
    let round = Round::of(c, &low, (8, 0), None).expect("home 1's round");
    let near = Near::new(c, round, START_S);
    let mut feet = near.parts[k].out(own);
    let first = feet;
    let mut carts = CartsAboard { near: vec![near], ..Default::default() };
    let (mut farthest, mut turned) = (0.0_f32, 0.0_f32);
    for t in 1..(1800 * 30) {
        carts.near[0].step(c, &[], START_S + f64::from(t) / 30.0, 1.0 / 30.0);
        if let Some((to, by)) = carts.carry(c, feet) {
            assert!(to.distance(feet) < 0.2, "{t}: thrown from {feet:?} to {to:?}");
            (feet, turned) = (to, turned + by);
        }
        let off = feet.distance(carts.near[0].parts[k].out(own));
        assert!(off < 0.05, "{t}: {off} m from where they stood on it");
        farthest = farthest.max(feet.distance(first));
    }
    assert!(farthest > 300.0 && turned.abs() > 6.0, "it took them {farthest} m and turned them {turned}");
}
