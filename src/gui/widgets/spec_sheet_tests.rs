//! The spec sheet's window (spec_sheet.rs): the ship's model reads in the app's own viewer, a change is asked for, taken
//! back or not kept, and what the sheet draws.
//! What its numbers are is crates/humanity-systems/src/ship_sheet_tests.rs.

use super::*;
use crate::gui::ui_snapshots::{render_page_png, render_page_png_covered, PHONE_BARS, PHONE_UPRIGHT};

/// The world ship's figures and its model's bytes, from the repo's data.
fn made() -> (humanity_systems::ship_sheet::ShipSheet, Vec<u8>) {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let ships = ShipSheets::load(&data, None, None).expect("the ship people live on");
    let sheet = ships.sheet(None).expect("its figures");
    let model = ships.model(&sheet).expect("its model");
    (sheet, model)
}

fn sheet() -> SpecSheet {
    let (ship, model) = made();
    SpecSheet::with(Thing::Ship(None), "colony.name_mothership", ship.facts, load::load("sheet.glb", &model).expect("the viewer reads it"))
}

/// THE WORKER KEEPS UP WITH A SLIDER: of the changes waiting for it only the newest is worked out, and what is drawn is
/// the last that could be built. With `asks.try_iter().last()` taken out it works out every one of them.
#[test]
fn the_worker_answers_the_newest_and_draws_what_can_be_built() {
    let run = |asked: &[Option<i64>]| {
        let (ask, asks) = channel();
        let (tell, told) = channel();
        asked.iter().enumerate().for_each(|(n, own)| ask.send((n as u32, own.map(|v| json!(v)))).unwrap());
        drop(ask);
        // A thing that can be built up to ten.
        let figures = |own: Option<&Value>| {
            let n = own.map_or(1, |v| v.as_i64().unwrap());
            Ok((n, json!({ "n": n }), if n > 10 { vec!["too many".to_string()] } else { Vec::new() }))
        };
        answer(asks, tell, figures, |n: &i64| Err(format!("drew {n}")));
        told.iter()
            .map(|news| match news {
                Told::Facts(n, Ok((facts, why))) => format!("{n}: {} {}", facts["n"], why.join("")),
                Told::Facts(n, Err(why)) => format!("{n}: {why}"),
                Told::Model(made) => made.err().unwrap(),
                Told::Done => "done".to_string(),
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(run(&[None]), ["0: 1 ", "drew 1", "done"]);
    assert_eq!(run(&[None, Some(4), Some(6)]), ["2: 6 ", "drew 6", "done"]);
    assert_eq!(run(&[Some(4), Some(60)]), ["1: 60 too many", "done"], "nothing is drawn of what can't be built");
}

/// A CHANGE IS A COPY'S: asked for, taken back whole however far the slider went, and stepped back by itself when it
/// can't be built, with the reason kept to read. The original never changes.
#[test]
fn a_change_is_asked_for_undone_and_stepped_back() {
    let (ask, asks) = channel();
    let (tell, told) = channel();
    let first = json!({ "order": { "wide": 10 } });
    let own = json!({ "order": { "wide": 10 } });
    let mut sheet = SpecSheet { facts: Some(Arc::new(first)), worker: Some((ask, told)), ..SpecSheet::blank(Thing::Ship(None), "a") };
    sheet.copy = Some(Copy { original: own.clone(), good: own.clone(), now: own, undo: Vec::new(), last: String::new(), name: String::new(), said: None, mine: Vec::new() });
    let ctx = Context::default();
    let wide = |sheet: &SpecSheet| sheet.copy.as_ref().unwrap().now["order"]["wide"].clone();
    let answered = |sheet: &mut SpecSheet, refused: &[&str]| {
        let (n, own) = asks.try_iter().last().expect("the change was asked for");
        tell.send(Told::Facts(n, Ok((json!({ "order": own }), refused.iter().map(|w| w.to_string()).collect())))).unwrap();
        tell.send(Told::Done).unwrap();
        sheet.poll(&ctx);
    };

    for to in [11, 12, 13] {
        sheet.change("order.wide", json!(to), true);
    }
    answered(&mut sheet, &[]);
    assert_eq!((wide(&sheet), sheet.facts.as_ref().unwrap()["order"]["wide"].clone()), (json!(13), json!(13)));
    assert!(sheet.unsaved());
    sheet.change("order.wide", json!(99), false);
    answered(&mut sheet, &["too wide"]);
    assert_eq!((wide(&sheet), sheet.facts.as_ref().unwrap()["order"]["wide"].clone()), (json!(13), json!(13)), "what can't be built is not kept");
    assert_eq!(sheet.refused, ["too wide"], "and says why");

    let undo = &mut sheet.copy.as_mut().unwrap().undo;
    assert_eq!(undo.len(), 1, "the slider's whole way is one step back, and the refused change none");
    let was = undo.pop().unwrap();
    sheet.put_back(was);
    answered(&mut sheet, &[]);
    assert_eq!(wide(&sheet), json!(10));
    assert!(!sheet.unsaved() && sheet.refused.is_empty());
    sheet.change("order.long", json!(1), false);
    assert!(asks.try_recv().is_err(), "there is no such place in it, so nothing is asked for");
}

/// A changed sheet closed without saving is there as it was when it is opened again; another thing's takes its place.
#[test]
fn an_unsaved_change_waits_for_the_sheet_to_open_again() {
    let mut place = Some(SpecSheet { hidden: true, all: true, ..SpecSheet::blank(Thing::Ship(Some("a".into())), "a") });
    open(&mut place, Thing::Ship(Some("a".into())), "a", false);
    let sheet = place.as_ref().unwrap();
    assert!(!sheet.hidden && sheet.all, "the same sheet");
}

/// THE APP'S OWN VIEWER READS THE SHIP'S MODEL, whole and to its size: its picture is the ship.
#[test]
fn the_viewer_reads_the_ships_model_to_its_size() {
    let (ship, bytes) = made();
    let model = load::load("sheet.glb", &bytes).expect("the viewer reads it");
    let size = model.bounds.max - model.bounds.min;
    let long = ship.plan.figures.ship_length_m as f32;
    println!("{} triangles, {} KB, {size}", model.triangles, bytes.len() / 1024);
    assert!((size.x - long).abs() < 2.0, "the model is {} m long, the ship {long}", size.x);
    assert!(model.triangles < 100_000, "{} triangles: too many for a picture this size", model.triangles);
}

/// The sheet as it opens on a desktop window, over the Colony page.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_spec_sheet() {
    let open = std::cell::RefCell::new(Some(sheet()));
    render_page_png("spec_sheet", 1600, 900, |ctx, theme, state| {
        crate::gui::pages::colony::draw(ctx, theme, state);
        draw_window(ctx, theme, &mut open.borrow_mut());
    });
}

/// With "More numbers" pressed, on a tall window.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_spec_sheet_more() {
    let open = std::cell::RefCell::new(Some(SpecSheet { all: true, ..sheet() }));
    render_page_png("spec_sheet_more", 1600, 900, |ctx, theme, state| {
        crate::gui::pages::colony::draw(ctx, theme, state);
        draw_window(ctx, theme, &mut open.borrow_mut());
    });
}

/// With "Change it" pressed: the sliders and choices, and why the last change was not kept.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_spec_sheet_change() {
    let why = humanity_core::i18n::tf("ship_gen.refusals.mast_needs_a_spine", &[("across", &"2,000 m")]);
    let mut changing = SpecSheet { changing: true, refused: vec![why], ..sheet() };
    let own = json!({ "order": changing.facts.as_ref().unwrap()["order"] });
    let mine = vec![("mine-1".to_string(), "Small and quick".to_string())];
    changing.copy = Some(Copy { original: own.clone(), good: own.clone(), now: own.clone(), undo: vec![own], last: String::new(), name: "Small and quick".into(), said: None, mine });
    let open = std::cell::RefCell::new(Some(changing));
    render_page_png("spec_sheet_change", 1600, 900, |ctx, theme, state| {
        crate::gui::pages::colony::draw(ctx, theme, state);
        draw_window(ctx, theme, &mut open.borrow_mut());
    });
}

/// On a phone upright: the model over the rows.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_spec_sheet_phone() {
    let open = std::cell::RefCell::new(Some(sheet()));
    render_page_png_covered("spec_sheet_phone", PHONE_UPRIGHT.0, PHONE_UPRIGHT.1, 200.0, PHONE_BARS, |ctx, theme, state| {
        theme.touch_style(ctx);
        crate::gui::pages::colony::draw(ctx, theme, state);
        draw_window(ctx, theme, &mut open.borrow_mut());
    });
}
