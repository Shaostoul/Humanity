//! A ship's spec sheet says what the generator works out, every row of it (ship_sheet.rs, data/sheets/ship.ron).

use super::*;
use humanity_core::spec_sheet::{put, value_at, words, Answer, Change, Sheet};

fn data_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn rows() -> Sheet {
    let text = std::fs::read_to_string(data_dir().join("sheets/ship.ron")).expect("data/sheets/ship.ron is there");
    Sheet::from_ron(&text).expect("data/sheets/ship.ron reads")
}

/// The ship people live on, and what its sheet is worked out from.
fn world() -> (ShipSheets, ShipSheet) {
    let ships = ShipSheets::load(&data_dir(), None, None).expect("the ship people live on");
    let ship = ships.sheet(None).expect("its figures");
    (ships, ship)
}

/// The facts of a ship with `to` at `at` in its order.
fn changed(ships: &ShipSheets, ship: &ShipSheet, at: &str, to: Value) -> ShipSheet {
    let mut own = json!({ "order": ship.facts["order"] });
    assert!(put(&mut own, at, to), "the order has no {at}");
    ships.sheet(Some(&own["order"])).unwrap_or_else(|why| panic!("{at} is set to what no order holds: {why}"))
}

/// The ship people live on the other ways its rows are about: led by a locomotive, and with its size asked for in homes.
fn others(ships: &ShipSheets, ship: &ShipSheet) -> [ShipSheet; 2] {
    let led = json!({ "Locomotive": { "diameter_m": 1200.0, "parking": "InLocomotive" } });
    [changed(ships, ship, "order.head", led), changed(ships, ship, "order.size", json!({ "HomesPerRing": 9000 }))]
}

/// EVERY ROW ANSWERS. For the ship people live on each one says something, but for a locomotive's, which say it of the
/// same ship led by one; for any other order a row says something or leaves itself out, and none asks for what nobody
/// knows.
#[test]
fn every_row_of_the_ships_sheet_answers() {
    let sheet = rows();
    let (ships, ship) = world();
    let [led, _] = others(&ships, &ship);
    for row in sheet.rows() {
        let said = words(row.unit, &row.answer(&ship.facts));
        println!("{:<44} {}", humanity_core::i18n::t_dyn(&row.label), said.as_deref().unwrap_or("-"));
        let of = if row.from.starts_with("order.head.Locomotive") { &led } else { &ship };
        assert!(words(row.unit, &row.answer(&of.facts)).is_some(), "'{}' says nothing of a ship that has it: {:?}", row.from, row.answer(&of.facts));
    }
    for (id, _) in &GenData::load(&data_dir()).expect("the generator's data").orders {
        let ship = ShipSheets::load(&data_dir(), None, Some(id)).and_then(|s| s.sheet(None)).expect("its figures");
        for row in sheet.rows() {
            assert_ne!(row.answer(&ship.facts), Answer::Unknown, "'{}' asks for what nobody knows of the ship {id}", row.from);
        }
    }
}

/// THE NUMBERS FOLLOW THE SHIP. A smaller ring in the order is another ship, and the sheet says that one.
#[test]
fn another_order_gives_another_sheet() {
    let (ships, before) = world();
    let after = changed(&ships, &before, "order.size.Radius", json!(before.plan.figures.radius_m * 0.8));
    let sheet = rows();
    let said = |ship: &ShipSheet, from: &str| {
        let row = sheet.rows().find(|r| r.from == from).unwrap_or_else(|| panic!("no row says {from}"));
        words(row.unit, &row.answer(&ship.facts))
    };
    for from in ["figures.homes", "figures.ship_length_m", "figures.width_m", "sums.weight_t", "sums.floor_across_m", "figures.turn_s", "sums.reactors_a_ring"] {
        assert_ne!(said(&before, from), said(&after, from), "{from} did not change with the order");
    }
    assert_eq!(said(&before, "order.gravity_g"), said(&after, "order.gravity_g"), "the weight people feel is the order's own, and was not changed");
    assert_eq!((said(&before, "sums.homes_open").is_some(), said(&after, "sums.homes_open")), (true, None), "nobody lives on a ship that is only being thought of");
}

/// EVERY CONTROL SETS SOMETHING. On the ship people live on, or on one that has the part it is about, each slider's ends
/// and each choice is an order the game reads, the ship is another one after it, and what can't be built says why in
/// words. A slider's row says the number the slider stands at.
#[test]
fn every_change_makes_another_ship_or_says_why_not() {
    let (sheet, (ships, ship)) = (rows(), world());
    let others = others(&ships, &ship);
    let mut tried = 0;
    for row in sheet.rows().filter(|r| r.change != Change::No) {
        let at = row.change.at().unwrap();
        let on = std::iter::once(&ship).chain(&others).find(|s| value_at(&s.facts, at).is_some()).unwrap_or_else(|| panic!("no ship has {at}"));
        let now = value_at(&on.facts, at).unwrap();
        let to: Vec<Value> = match &row.change {
            Change::Slide { least, most, step, each, .. } => {
                let shown = now.as_f64().unwrap() / each;
                let Answer::Number(says) = row.answer(&on.facts) else { panic!("{at} slides, and its row says no number") };
                // Homes are asked for, and the ring that holds them holds a few more.
                assert!(says == shown || at.ends_with("HomesPerRing") && (shown..shown * 1.1).contains(&says), "{at}: the row says {says}, the slider {shown}");
                assert!((*least..=*most).contains(&shown), "{at}: {shown} is off the slider, {least} to {most}");
                assert!(*step > 0.0 && *step <= (most - least) / 5.0, "{at}: steps of {step}");
                let set = |n: f64| if now.is_f64() { json!(n * each) } else { json!((n * each) as u64) };
                vec![set(*least), set(*most)]
            }
            change => {
                let of = change.choices(&on.facts);
                assert_eq!(of.iter().filter(|c| c.is_now(now)).count(), 1, "{at}: one of its choices is the one it has");
                for key in of.iter().flat_map(|c| [&c.label, &c.hint]) {
                    let said = humanity_core::i18n::t_dyn(key);
                    assert_ne!(said, key, "data/i18n/en.json has no words for {key}");
                }
                of.into_iter().filter(|c| !c.is_now(now)).map(|c| c.is).collect()
            }
        };
        assert!(!to.is_empty(), "{at} has nothing else to be");
        for to in to {
            let after = changed(&ships, on, at, to.clone());
            assert!(after.order != on.order, "{at} set to {to} is the same ship");
            for why in ships.refused(&after) {
                assert!(!why.contains("{{") && why.contains(' '), "{at} set to {to}: {why}");
                println!("{at} = {to}: {why}");
            }
            tried += 1;
        }
    }
    println!("{tried} changes tried");
}

/// A CHANGE THAT CAN'T BE BUILT SAYS SO, and the ship people live on can be built.
#[test]
fn the_ship_can_be_built_and_a_wider_one_says_what_it_lacks() {
    let (ships, ship) = world();
    assert_eq!(ships.refused(&ship), Vec::<String>::new());
    let wide = changed(&ships, &ship, "order.size.Radius", json!(ship.plan.figures.radius_m * 2.0));
    assert!(ships.refused(&wide)[0].contains("MPa"), "{:?}", ships.refused(&wide));
    let stronger = changed(&ships, &wide, "order.hull_material", json!("carbon_t700s_composite"));
    assert_eq!(ships.refused(&stronger), Vec::<String>::new(), "a stronger wall holds it");
    let bare = changed(&ships, &ship, "order.tail", json!("None"));
    assert!(ships.refused(&bare)[0].contains("spine"), "{:?}", ships.refused(&bare));
}

/// A person's own ship has a sheet as any other has, and isn't one people live on.
#[test]
fn a_ship_of_ones_own_has_its_sheet() {
    let designs = humanity_core::test_temp::dir("sheet-designs");
    let (_, ship) = world();
    let id = mine::save(&designs, "Ours", &Order { cars: 2, ..ship.order.clone() }).expect("saved");
    let ours = ShipSheets::load(&data_dir(), Some(&designs), Some(&id)).and_then(|s| s.sheet(None)).expect("its figures");
    assert_eq!((ours.plan.name_key.as_str(), ours.plan.figures.homes), ("Ours", 2 * ship.plan.figures.homes));
    assert_eq!(ours.facts["sums"]["homes_open"], Value::Null);
}

/// NO NUMBER IS TYPED INTO THE SHEET'S WORDS: a figure in a label or a hint would stay when the ship changed.
#[test]
fn the_sheets_words_hold_no_figures() {
    let sheet = rows();
    let choices: Vec<_> = sheet.rows().flat_map(|r| if let Change::Pick { of, .. } = &r.change { of.clone() } else { Vec::new() }).collect();
    let choices = choices.iter().flat_map(|c| [&c.label, &c.hint]);
    let keys = sheet.rows().flat_map(|r| [&r.label, &r.hint]).chain(choices).chain(sheet.groups.iter().map(|g| &g.title)).chain([&sheet.about]);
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
/// app makes of the ship people live on today. Fails when the ship changed and they were not written again.
#[test]
fn the_websites_sheet_is_the_apps() {
    let folder = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("web/shared/sheets");
    let (ships, ship) = world();
    let words = serde_json::to_string_pretty(&web_sheet(&ship)).expect("plain JSON") + "\n";
    let model = ships.model(&ship).expect("its model");
    if std::env::var("HUMANITY_WRITE_SPEC_SHEETS").as_deref() == Ok("1") {
        std::fs::create_dir_all(&folder).expect("web/shared/sheets/");
        std::fs::write(folder.join("ship.json"), &words).expect("write ship.json");
        std::fs::write(folder.join("ship.glb"), &model).expect("write ship.glb");
    }
    let again = "write them again with HUMANITY_WRITE_SPEC_SHEETS=1 node scripts/lib-tests.js --crate humanity-systems the_websites_sheet";
    let have = std::fs::read_to_string(folder.join("ship.json")).unwrap_or_default().replace("\r\n", "\n");
    assert!(have == words, "web/shared/sheets/ship.json is not the app's sheet of the ship; {again}");
    assert!(std::fs::read(folder.join("ship.glb")).unwrap_or_default() == model, "web/shared/sheets/ship.glb is not the app's model of the ship; {again}");
}
