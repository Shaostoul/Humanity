//! A ship's spec sheet says what the generator works out, every row of it (ship_sheet.rs, data/sheets/ship.ron).

use super::*;
use humanity_core::spec_sheet::{words, Answer, Sheet};

fn data_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn rows() -> Sheet {
    let text = std::fs::read_to_string(data_dir().join("sheets/ship.ron")).expect("data/sheets/ship.ron is there");
    Sheet::from_ron(&text).expect("data/sheets/ship.ron reads")
}

/// EVERY ROW ANSWERS. For the ship people live on each one says something; for any other order it says something or
/// leaves itself out, and none asks for what nobody knows.
#[test]
fn every_row_of_the_ships_sheet_answers() {
    let sheet = rows();
    let ship = world_ship_sheet(&data_dir()).expect("the world ship's figures");
    for row in sheet.rows() {
        let said = words(row.unit, &row.answer(&ship.facts));
        println!("{:<44} {}", humanity_core::i18n::t_dyn(&row.label), said.as_deref().unwrap_or("-"));
        assert!(said.is_some(), "'{}' says nothing of the ship people live on: {:?}", row.from, row.answer(&ship.facts));
    }
    let data = GenData::load(&data_dir()).expect("the generator's data");
    for (id, _) in &data.orders {
        let ship = ship_sheet(&data, id, &ShipPowerData::load(), None).expect("its figures");
        for row in sheet.rows() {
            assert_ne!(row.answer(&ship.facts), Answer::Unknown, "'{}' asks for what nobody knows of the ship {id}", row.from);
        }
    }
}

/// THE NUMBERS FOLLOW THE SHIP. Another number of homes a ring in the order is another ship, and the sheet says that one.
#[test]
fn another_order_gives_another_sheet() {
    let mut data = GenData::load(&data_dir()).expect("the generator's data");
    let id = humanity_ship::drums::Drums::load(&data_dir()).expect("drums.ron").world_ship;
    let before = ship_sheet(&data, &id, &ShipPowerData::load(), None).unwrap();
    data.orders.iter_mut().find(|(o, _)| *o == id).unwrap().1.homes_per_ring *= 2;
    let after = ship_sheet(&data, &id, &ShipPowerData::load(), None).unwrap();
    let sheet = rows();
    let said = |ship: &ShipSheet, from: &str| {
        let row = sheet.rows().find(|r| r.from == from).unwrap_or_else(|| panic!("no row says {from}"));
        words(row.unit, &row.answer(&ship.facts))
    };
    for from in ["figures.homes", "figures.ship_length_m", "figures.width_m", "sums.weight_t", "sums.floor_across_m", "figures.turn_s", "sums.reactors_a_ring"] {
        assert_ne!(said(&before, from), said(&after, from), "{from} did not change with the order");
    }
    assert_eq!(said(&before, "order.gravity_g"), said(&after, "order.gravity_g"), "the weight people feel is the order's own, and was not changed");
}

/// NO NUMBER IS TYPED INTO THE SHEET'S WORDS: a figure in a label or a hint would stay when the ship changed.
#[test]
fn the_sheets_words_hold_no_figures() {
    let sheet = rows();
    let keys = sheet.rows().flat_map(|r| [&r.label, &r.hint]).chain(sheet.groups.iter().map(|g| &g.title)).chain([&sheet.about]);
    for key in keys {
        let said = humanity_core::i18n::t_dyn(key);
        assert_ne!(said, key, "data/i18n/en.json has no words for {key}");
        assert!(!said.bytes().any(|b| b.is_ascii_digit()), "{key} has a figure typed into it: {said}");
    }
}
