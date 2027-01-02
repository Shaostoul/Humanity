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

/// THE NUMBERS FOLLOW THE SHIP. A smaller ring in the order is another ship, and the sheet says that one.
#[test]
fn another_order_gives_another_sheet() {
    let mut data = GenData::load(&data_dir()).expect("the generator's data");
    let id = humanity_ship::drums::Drums::load(&data_dir()).expect("drums.ron").world_ship;
    let before = ship_sheet(&data, &id, &ShipPowerData::load(), None).unwrap();
    data.orders.iter_mut().find(|(o, _)| *o == id).unwrap().1.size = humanity_ship::ship_gen::RingSize::Radius(before.plan.figures.radius_m * 0.8);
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

/// The website's sheet: its rows with their answers already said, for the ship people live on (web/shared/spec-sheet.js
/// puts the words round them). The generator does not run in a browser, so the app writes it.
fn web_sheet(ship: &ShipSheet) -> Value {
    let row = |r: &humanity_core::spec_sheet::Row| {
        let figure = |n: f64| humanity_core::spec_sheet::said(r.unit, n);
        let mut out = match r.answer(&ship.facts) {
            Answer::Name(key) => json!({ "name": key }),
            Answer::Number(n) => {
                let (unit, n, m) = figure(n);
                json!({ "unit": unit, "n": n, "m": m })
            }
            Answer::Two(a, b) => {
                let (unit, n, m) = figure(b);
                json!({ "first": figure(a).1, "unit": unit, "n": n, "m": m })
            }
            Answer::None | Answer::Unknown => return None,
        };
        out["label"] = json!(r.label);
        out["hint"] = json!(r.hint);
        out["more"] = json!(r.more);
        out.as_object_mut()?.retain(|_, v| !v.is_null() && *v != json!(false));
        Some(out)
    };
    let sheet = rows();
    let groups: Vec<Value> = sheet.groups.iter().map(|g| json!({ "title": g.title, "rows": g.rows.iter().filter_map(row).collect::<Vec<_>>() })).collect();
    json!({
        "_generated": "By the app (crates/humanity-systems/src/ship_sheet_tests.rs, `the_websites_sheet_is_the_apps`) from data/sheets/ship.ron and the ship generated from data/ship/, with ship.glb beside it. Do not edit by hand: run HUMANITY_WRITE_SPEC_SHEETS=1 node scripts/lib-tests.js --crate humanity-systems the_websites_sheet after a change to the ship.",
        "about": sheet.about,
        "groups": groups,
    })
}

/// THE WEBSITE'S SHEET IS THE APP'S, its numbers and its model: web/shared/sheets/ship.json and ship.glb are what the
/// app makes of the ship people live on today. Fails when the ship changed and they were not written again, and then puts
/// both as they should be into target/website-sheets/, which a run on GitHub keeps as `website-sheets` (verify.yml).
#[test]
fn the_websites_sheet_is_the_apps() {
    let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT"));
    let folder = root.join("web/shared/sheets");
    let ship = world_ship_sheet(&data_dir()).expect("the world ship's figures");
    let words = serde_json::to_string_pretty(&web_sheet(&ship)).expect("plain JSON") + "\n";
    let model = humanity_ship::ship_model::load_glb(&data_dir(), &ship.plan, &ship.order.hull_material).expect("its model");
    let write = |to: &std::path::Path| {
        std::fs::create_dir_all(to).expect("a folder for the website's ship");
        std::fs::write(to.join("ship.json"), &words).expect("write ship.json");
        std::fs::write(to.join("ship.glb"), &model).expect("write ship.glb");
    };
    if std::env::var("HUMANITY_WRITE_SPEC_SHEETS").as_deref() == Ok("1") {
        write(&folder);
    }
    let same_words = std::fs::read_to_string(folder.join("ship.json")).unwrap_or_default().replace("\r\n", "\n") == words;
    let same_model = std::fs::read(folder.join("ship.glb")).unwrap_or_default() == model;
    // None of an earlier run may be taken for this one's.
    let kept = root.join("target/website-sheets");
    let _ = std::fs::remove_dir_all(&kept);
    if !(same_words && same_model) {
        write(&kept);
    }
    let again = "the right ones are in target/website-sheets/ now (from a run on GitHub: gh run download <run> -n website-sheets -D web/shared/sheets); \
                 or HUMANITY_WRITE_SPEC_SHEETS=1 node scripts/lib-tests.js --crate humanity-systems the_websites_sheet";
    assert!(same_words, "web/shared/sheets/ship.json is not the app's sheet of the ship; {again}");
    assert!(same_model, "web/shared/sheets/ship.glb is not the app's model of the ship; {again}");
}
