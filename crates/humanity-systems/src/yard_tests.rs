//! The ship's yard on the game's own data (docs/design/ore-to-parts.md rung 7).

use super::*;
use std::collections::HashMap;

fn data_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn shipped() -> Yard {
    Yard::from_ron(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/yard.ron"))).expect("yard.ron reads")
}

/// The game `days` after its world began, with this in home storage.
fn world(yard: Yard, days: f64, stock: &[(&str, u32)]) -> DataStore {
    let mut data = DataStore::new();
    data.insert(refining::BOOK_KEY, RockBook::load(&data_dir()).expect("rock.ron reads"));
    data.insert(YARD_KEY, yard);
    data.insert(GIVEN_KEY, Mutex::new(0.0_f64));
    let mut clock = crate::time::GameTime::default();
    clock.set_elapsed(days * 86_400.0);
    data.insert("game_time", Mutex::new(clock));
    data.insert("home_stock", Mutex::new(stock.iter().map(|(id, n)| (id.to_string(), *n)).collect::<HashMap<_, _>>()));
    data
}

/// A RING IS A YEAR'S WORK, BUILT FROM REAL TONNES. The master plan's own figures (1.14: 348 million tonnes in a
/// 365-day leg on 57 GW), worked back from the data: the reactors melt 39,583 t an hour, a little less than the
/// 4,000 heads lay (40,000) and than five harvesters bring (100,000 t of rock each ten hours, 98.5% of it iron and
/// nickel). So power sets the pace, a ring takes 366 days, and it eats a metal asteroid 543 m across.
///
/// Seen red 2026-12-22 with the pace taken from the fastest of the three: "power sets it".
#[test]
fn a_ring_is_a_years_work_built_from_real_tonnes() {
    let book = RockBook::load(&data_dir()).unwrap();
    let yard = shipped();
    assert!((yard.share_of_rock(&book) - 0.985).abs() < 0.002, "{}", yard.share_of_rock(&book));
    let (pace, limit) = yard.pace(&book);
    assert_eq!(limit, Limit::Power, "power sets it");
    assert!((pace - 39_583.3).abs() < 1.0, "{pace} t an hour");

    let start = shown(&world(shipped(), 0.0, &[])).unwrap();
    assert_eq!((start.built, start.sector, start.sectors), (0, 1, 134));
    assert!((start.days_left - 366.3).abs() < 0.1, "a year: {} days", start.days_left);
    assert!((start.asteroid_m - 543.0).abs() < 2.0, "{} m across", start.asteroid_m);
    assert!((start.load_every_h - 2.49).abs() < 0.01, "a load every {} hours", start.load_every_h);

    // A hundred days on: 95 million tonnes, the 37th sector. Two years on: one ring whole, the next nearly so.
    let later = shown(&world(shipped(), 100.0, &[])).unwrap();
    assert_eq!((later.built, later.sector), (0, 37), "{later:?}");
    assert!((later.laid_t - 9.5e7).abs() < 1e4, "{}", later.laid_t);
    let years = shown(&world(shipped(), 730.0, &[])).unwrap();
    assert_eq!((years.built, years.sector), (1, 133), "{years:?}");
}

/// The least of rock, heads and power sets the pace, whichever it is; numbers that cannot be are refused.
#[test]
fn the_least_of_the_three_sets_the_pace() {
    let book = RockBook::load(&data_dir()).unwrap();
    let with = |change: &dyn Fn(&mut Yard)| {
        let mut y = shipped();
        change(&mut y);
        y.pace(&book)
    };
    assert_eq!(with(&|y| y.harvesters = 4).1, Limit::Rock);
    assert_eq!(with(&|y| y.heads = 100), (1000.0, Limit::Heads));
    assert_eq!(with(&|y| y.rock = "cheese".into()), (0.0, Limit::Rock), "no such rock");
    let text = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/yard.ron"));
    for (from, to, why) in [("heads: 4000,", "heads: 0,", "above 0"), ("\"steel_beads_g\"", "\"hammer_0\"", "not counted in grams")] {
        assert!(text.contains(from));
        assert!(Yard::from_ron(&text.replace(from, to)).unwrap_err().contains(why), "{to}");
    }
    assert_eq!(Yard::load(&data_dir()), Some(shipped()));
}

/// WHAT A HOME GIVES IS IN THE RING, once: 10 t out of 9 t of iron and 3 t of nickel takes all the iron and a tonne
/// of the nickel, and the ring is 10 t further on. More than there is moves nothing.
///
/// Seen red 2026-12-22 with `give` not taking from storage: "the iron went first".
#[test]
fn what_a_home_gives_is_in_the_ring() {
    let data = world(shipped(), 10.0, &[("iron_beads_g", 9_000_000), ("nickel_beads_g", 3_000_000), ("gold_beads_g", 5)]);
    let before = shown(&data).unwrap();
    assert_eq!((before.to_give_g, before.given_t), (12_000_000, 0.0));
    let home = HomeStore::here(&data);
    assert!(give(&data, &home, 13_000_000).is_err() && give(&data, &home, 0).is_err());
    assert_eq!(shown(&data).unwrap(), before, "a refusal moves nothing");

    assert!(give(&data, &home, 10_000_000).unwrap().contains("10 t"));
    assert_eq!((home.count("iron_beads_g"), home.count("nickel_beads_g"), home.count("gold_beads_g")), (0, 2_000_000, 5), "the iron went first");
    let after = shown(&data).unwrap();
    assert!((after.laid_t - before.laid_t - 10.0).abs() < 1e-6, "the ring is 10 t further on");
    assert!((after.given_t - 10.0).abs() < 1e-9 && (after.given_m2 - 10.0 / 4.65).abs() < 1e-9);
    set_given_t(&data, f64::NAN);
    assert_eq!(given_t(&data), 0.0, "a broken save gives nothing");
}
