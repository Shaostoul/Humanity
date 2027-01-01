//! The cargo hall: that its machines have time for their work, go through nothing, and that no crate comes from nowhere.

use std::collections::BTreeMap;

use super::*;
use crate::ways::carts::Moving;

fn shipped() -> (Lowest, Moving, Round) {
    let data = Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let halls = Halls::load(&data).unwrap_or_else(|e| panic!("{e}"));
    let moving = Moving::load(&data, &halls).unwrap_or_else(|e| panic!("{e}"));
    let low = crate::ring_plots::world_ship(&data).unwrap_or_else(|e| panic!("{e}")).lowest.as_deref().cloned().expect("a lowest floor");
    let round = Round::of(&moving.carts, &low, (8, 0), Some(moving.cargo.dock_at(&low))).expect("home 1's round by the cargo hall");
    (low, moving, round)
}

/// A whole number of rounds from the clock's start, as the clock stands these years.
const START_S: f64 = 1800.0 * 996_000.0;

/// THE WORK OF EVERY BEAT FITS IN IT, with the carts' crates and without, for as long as it takes until every home had its turn; and the
/// crane never reaches for a cart that is not there.
#[test]
fn cargo_every_beat_has_time_for_its_work() {
    let (_, moving, round) = shipped();
    let (carts, cargo) = (&moving.carts, &moving.cargo);
    let day = carts.every_s * 48.0;
    for store in &cargo.stores {
        let places = store.places();
        let asks = |k: i64| cargo.asks(store, carts, Some(&round), k);
        let (mut longest, mut asked) = (0.0_f64, 0);
        for k in 0..(day / store.every_s) as i64 {
            let begins = (START_S / store.every_s).ceil() * store.every_s + k as f64 * store.every_s;
            let w = store.work(&places, begins, asks);
            longest = longest.max(w.over_s);
            let a = asks(w.beat);
            asked += usize::from(a.takes.is_some()) + usize::from(a.gives.is_some());
            if a.takes.is_some() || a.gives.is_some() {
                let t = begins.rem_euclid(carts.every_s);
                assert!(t > round.busy_s() && t + store.every_s < carts.every_s, "beat {k}: the crane is at the cart {t} s into its round");
            }
        }
        println!("CARGO: '{}' has {} places, works up to {longest:.0} s of its {:.0}, hands {asked} crates on and off carts in a day", store.id, places.len(), store.every_s);
        assert!(longest < store.every_s - 1.0, "'{}' needs {longest:.1} s for a beat of {} s", store.id, store.every_s);
        assert_eq!(asked > 0, store.id == cargo.dock_store);
    }
    // What a cart brings and takes along is all seen to, however the homes' turns fall.
    let n0 = (START_S / carts.every_s) as i64;
    for n in n0..n0 + 48 {
        let (off, on, stands) = round.at_dock(n);
        let handed = cargo.handed(carts, &round, stands.1 - 1.0);
        assert_eq!(handed.len(), off.len() + on.len());
        for h in &handed {
            assert!((stands.0..stands.1).contains(&h.at_s), "round {n}: a crate changes hands at {} and the cart stands there from {} to {}", h.at_s, stands.0, stands.1);
        }
        let mut holds: Vec<usize> = on.clone();
        holds.sort_unstable();
        holds.dedup();
        assert_eq!(holds.len(), on.len(), "round {n}: two crates in one place");
    }
}

/// NOTHING JUMPS AND NOTHING IS LOST: over three hours every thing in the hall is at one place at a time, moves no faster than what carries it,
/// and comes and goes only where a belt ends, a pallet stands or a cart takes it.
#[test]
fn cargo_every_thing_is_somewhere() {
    let (_, moving, round) = shipped();
    let (carts, cargo) = (&moving.carts, &moving.cargo);
    for store in &cargo.stores {
        let places = store.places();
        let asks = |k: i64| cargo.asks(store, carts, Some(&round), k);
        let start = (START_S / store.every_s).ceil() * store.every_s + 0.05;
        let dt = 0.1;
        let fastest = (store.machine.runs.0.hypot(store.machine.lifts.0).hypot(store.machine.reaches.0) * dt * 1.05) as f32 + 0.01;
        let mut was: BTreeMap<i64, Vec3> = BTreeMap::new();
        let mut forks: Option<Work> = None;
        for step in 0..(3.0 * 3600.0 / dt) as i64 {
            let w = store.work(&places, start + step as f64 * dt, asks);
            if let Some(f) = forks {
                let d = Vec3::new(w.reach - f.reach, w.y - f.y, w.z - f.z).length();
                assert!(d < fastest, "'{}' at {step}: the machine jumps {d} m", store.id);
                // (Within the aisle it runs; reaching out it stands.)
                assert!(w.reach.abs() < 0.02 || (w.z - f.z).abs() < 0.02, "'{}' at {step}: it runs with its forks out", store.id);
            }
            forks = Some(w);
            let mut now: BTreeMap<i64, Vec3> = BTreeMap::new();
            for (n, at) in store.stand(places.len(), &w).into_iter().map(|(p, n)| (n, places[p])).chain(store.loose(&places, &w, asks)) {
                if let Some(other) = now.insert(n, at) {
                    panic!("'{}' at {step}: thing {n} is at {other:?} and at {at:?}", store.id);
                }
            }
            for (n, at) in &now {
                if let Some(before) = was.get(n) {
                    assert!(before.distance(*at) < fastest.max(0.06), "'{}' at {step}: thing {n} jumps from {before:?} to {at:?}", store.id);
                }
            }
            let lasts = (store.stand(places.len(), &w).len() as i64) * 2;
            for (n, at) in was.iter().filter(|(n, _)| !now.contains_key(n)) {
                // Gone: at the end of a belt, or onto a cart. (A pallet taken back in is another number with the same looks.)
                let off = match &store.hands {
                    Hands::Belts { to_x, .. } => (at.x - to_x).abs() < 0.1 || at.distance(w.gives) < 0.2,
                    Hands::Stands(s) => s.iter().any(|p| at.distance(Vec3::from(*p)) < 0.1),
                };
                assert!(off, "'{}' at {step}: thing {n} vanished at {at:?}", store.id);
                assert!(w.beat - n < lasts);
            }
            was = now;
        }
    }
}

/// What a pallet looks like does not change while it stands at the packing machine and goes back.
#[test]
fn cargo_a_pallet_comes_back_as_it_went() {
    let (_, moving, _) = shipped();
    let store = moving.cargo.stores.iter().find(|s| matches!(s.hands, Hands::Stands(_))).expect("a store with stands");
    let places = store.places();
    let none = |_: i64| Asks::default();
    let looks_at = |t: f64, at: Vec3| {
        let w = store.work(&places, t, none);
        store.loose(&places, &w, none).into_iter().filter(|(_, p)| p.distance(at) < 0.01).map(|(n, _)| store.look(n, places.len()).to_string()).collect::<Vec<_>>()
    };
    let Hands::Stands(stands) = &store.hands else { unreachable!() };
    for k in 0..200 {
        let begins = ((START_S / store.every_s).floor() + f64::from(k)) * store.every_s;
        for s in stands {
            let (before, after) = (looks_at(begins - 0.1, (*s).into()), looks_at(begins + 0.1, (*s).into()));
            assert!(before.len() == 1 && before == after, "beat {k}: {before:?} turned into {after:?}");
        }
    }
}

/// THE MACHINES GO THROUGH NOTHING: what runs in an aisle stays clear of the racks, the fences and the machines beside it all along, and the
/// whole hall is on one plate, clear of the way across it.
#[test]
fn cargo_the_aisles_are_clear() {
    let (low, moving, _) = shipped();
    let (cargo, things) = (&moving.cargo, &moving.things);
    let bounds = |id: &str| {
        let mut b = (Vec3::INFINITY, Vec3::NEG_INFINITY);
        for (lo, hi) in things.of(id).expect("a thing").bounds() {
            b = (b.0.min(lo), b.1.max(hi));
        }
        b
    };
    let solid: Vec<(Vec3, Vec3)> = cargo.stores.iter().flat_map(Store::solids).chain(cargo.stops.iter().map(|(a, b)| (Vec3::from(*a), Vec3::from(*b)))).collect();
    for store in &cargo.stores {
        let places = store.places();
        let Hands::Belts { takes, gives, .. } = &store.hands else { continue };
        let ends = [takes.2, gives.2];
        let z = places.iter().map(|p| p.z).chain(ends).fold((f32::MAX, f32::MIN), |a, z| (a.0.min(z), a.1.max(z)));
        for id in [&store.machine.frame, &store.machine.carriage] {
            let (lo, hi) = bounds(id);
            let swept = (Vec3::new(store.aisle_x + lo.x, 0.2, z.0 + lo.z), Vec3::new(store.aisle_x + hi.x, 9.0, z.1 + hi.z));
            for (a, b) in &solid {
                assert!(swept.0.cmpge(*b).any() || swept.1.cmple(*a).any(), "'{id}' runs {swept:?} through {a:?}..{b:?}");
            }
        }
    }
    let plate = low.floor.plate(cargo.plate).z;
    for (a, b) in &solid {
        assert!(a.z > 4.5 && f64::from(b.z) < plate[1] - plate[0] - 4.5, "{a:?}..{b:?} is in the way across the hall");
        assert!(a.x >= 0.0 && b.x < 40.0);
    }
}
