//! The ship's hauler on the game's own data (docs/design/ore-to-parts.md section 4.5).
//!
//! Seen red before each was trusted, by the break it names.

use super::*;
use crate::inventory::ItemRegistry;
use crate::refining::{Kept, Pace, KEPT_KEY, PACE_KEY};
use std::collections::HashMap;

fn data_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn shipped() -> Hauler {
    Hauler::from_ron(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/mining/hauler.ron"))).expect("hauler.ron reads")
}

/// A home at `pace` that asked for `rock`, with this in its storage.
fn home(pace: Pace, rock: Option<&str>, stock: &[(&str, u32)]) -> DataStore {
    let mut data = DataStore::new();
    let read = |f: &str| std::fs::read(data_dir().join(f)).unwrap();
    data.insert("item_registry", ItemRegistry::from_csv(&read("items.csv")).unwrap());
    data.insert(refining::BOOK_KEY, RockBook::load(&data_dir()).expect("rock.ron reads"));
    data.insert(KEPT_KEY, Mutex::new(Kept::default()));
    data.insert(PACE_KEY, pace);
    data.insert(HAULER_KEY, shipped());
    data.insert(SHARE_KEY, Mutex::new(Share { rock: rock.map(str::to_string), done: 0.0 }));
    data.insert("home_stock", Mutex::new(stock.iter().map(|(id, n)| (id.to_string(), *n)).collect::<HashMap<_, _>>()));
    data.insert("home_stock_outputs", Mutex::new(Load::new()));
    crate::notices::register(&mut data);
    data
}

/// The loads of `hours` away, by the storage's own count.
fn away(data: &DataStore, hours: f64) -> Vec<(f64, Load)> {
    while_away(data, hours * 3600.0, |id| stored(data, id))
}

fn filed(data: &DataStore) -> Load {
    data.get::<Mutex<Load>>("home_stock_outputs").unwrap().lock().unwrap().clone()
}

fn of(load: &Load, id: &str) -> f64 {
    load.iter().find(|(i, _)| i == id).map_or(0.0, |(_, n)| f64::from(*n))
}

/// A HOME'S SHARE COMES EVERY 200 HOURS, TAKEN APART. 1,000 t among a hundred homes is 10 t, at 5 t an hour.
/// Stony rock holds 271.5 kg of iron and 11.1 kg of aluminium a tonne (data/asteroids/rock.ron), so 2.7 t of the
/// one and 111 kg of the other come by the freight door, with no slag, and the person is told. One second before,
/// nothing had. At the simplified speed the same load takes a sixtieth of the time.
///
/// Seen red 2026-12-22 with `tick` not landing what came: "2.7 t of iron".
#[test]
fn a_homes_share_comes_when_the_plant_is_through_with_it() {
    for (pace, hours) in [(Pace::Realistic, 200.0), (Pace::Simplified { faster: 60.0 }, 200.0 / 60.0)] {
        let data = home(pace, Some("stony"), &[]);
        tick(&data, hours * 3600.0 - 1.0);
        assert!(filed(&data).is_empty(), "not yet, at {pace:?}");
        tick(&data, 2.0);
        let load = filed(&data);
        let (iron, aluminum) = (of(&load, "iron_beads_g") / 1e6, of(&load, "aluminum_beads_g") / 1e3);
        assert!((iron - 2.715).abs() < 0.02, "2.7 t of iron, not {iron}: {load:?}");
        assert!((aluminum - 111.0).abs() < 1.0, "111 kg of aluminium, not {aluminum}");
        assert_eq!(of(&load, "slag_g"), 0.0, "the slag stays at the plant");
        assert!(of(&load, "gold_beads_g") >= 2.0, "and the 2.2 g of gold");
        let said = crate::notices::said(&data);
        assert!(said.iter().any(|n| n.contains("your share of the ship's hauler") && n.contains("10 t of Stony rock")), "{said:?}");
        tick(&data, 3600.0);
        assert_eq!(filed(&data).len(), load.len(), "the next is not here an hour later");
    }
}

/// NOTHING COMES TO A HOME THAT ASKED FOR NOTHING, and a changed mind loses no time: half way to a load of stony
/// rock, metallic asked for instead comes at the time the stony load would have.
#[test]
fn a_home_gets_what_it_asked_for_and_loses_no_time_by_changing_it() {
    let data = home(Pace::Realistic, None, &[]);
    assert!(away(&data, 3000.0).is_empty(), "nobody asked");
    ask_for(&data, Some("stony".into()));
    assert!(away(&data, 100.0).is_empty(), "half way");
    ask_for(&data, Some("metallic".into()));
    let came = away(&data, 100.001);
    assert_eq!(came.len(), 1, "it came on time");
    assert!((of(&came[0].1, "iron_beads_g") / 1e6 - 9.06).abs() < 0.1, "metal rock, 906 kg of iron a tonne: {came:?}");
    ask_for(&data, None);
    assert_eq!(share(&data), Share::default(), "none asked for, none on its way");
}

/// THE TIME AWAY BRINGS EVERY LOAD, EACH AT ITS HOUR, AND STOPS AT ENOUGH. Thirty days are three loads of 200
/// hours, and 120 hours of the fourth. A home with 995 t of iron already takes one load of metallic rock, which puts
/// it over a thousand, and no more; one that has a thousand takes none, and is told so on the panel.
///
/// Seen red 2026-12-22 with `enough_of` answering nothing always: "one load, then enough" (left: 3, right: 1).
#[test]
fn the_time_away_brings_every_load_until_the_home_has_enough() {
    let month = 30.0 * 24.0;
    let data = home(Pace::Realistic, Some("metallic"), &[]);
    let came = away(&data, month);
    let hours: Vec<f64> = came.iter().map(|(at, _)| at / 3600.0).collect();
    assert_eq!(hours.len(), 3, "{hours:?}");
    assert!(hours.iter().zip([200.0, 400.0, 600.0]).all(|(got, want)| (got - want).abs() < 0.01), "{hours:?}");
    assert!((share(&data).done - 0.6).abs() < 1e-6, "120 of the next 200 hours");

    let nearly = home(Pace::Realistic, Some("metallic"), &[("iron_beads_g", 995_000_000)]);
    assert_eq!(filed(&data).iter().filter(|(id, _)| id == "iron_beads_g").count(), 3, "all three are in storage");
    assert_eq!(away(&nearly, month).len(), 1, "one load, then enough");
    let full = home(Pace::Realistic, Some("metallic"), &[("iron_beads_g", 1_000_000_000)]);
    assert!(away(&full, month).is_empty());
    let line = |data: &DataStore| shown(data, 1.0, |s| format!("{:.0} h", s / 3600.0)).expect("the panel shows it").line;
    assert!(line(&full).contains("holds 1,000 t of Iron Beads"), "{}", line(&full));
    assert!(line(&data).contains("10 t of Metallic rock is yours") && line(&data).contains("80 h"), "{}", line(&data));
    assert!(line(&home(Pace::Realistic, None, &[])).contains("Choose a kind"));
}

/// Numbers that cannot be are refused, with what is wrong said.
#[test]
fn numbers_that_cannot_be_are_refused() {
    assert_eq!(Hauler::load(&data_dir()), Some(shipped()));
    let text = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/mining/hauler.ron"));
    for (from, to, why) in [("homes: 100,", "homes: 0,", "above 0"), ("enough_t: 1000.0,", "enough_t: 5000.0,", "stay under 4000 t")] {
        assert!(text.contains(from));
        let err = Hauler::from_ron(&text.replace(from, to)).unwrap_err();
        assert!(err.contains(why), "{to}: {err}");
    }
}
