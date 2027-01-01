//! The spec sheet's window (spec_sheet.rs): the ship's model reads in the app's own viewer, and what the sheet draws.
//! What its numbers are is crates/humanity-systems/src/ship_sheet_tests.rs.

use super::*;
use crate::gui::model_view::load;
use crate::gui::ui_snapshots::{render_page_png, render_page_png_covered, PHONE_BARS, PHONE_UPRIGHT};

/// The world ship's figures and its model's bytes, from the repo's data.
fn made() -> (humanity_systems::ship_sheet::ShipSheet, Vec<u8>) {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let sheet = humanity_systems::ship_sheet::world_ship_sheet(&data).expect("the world ship's figures");
    let model = humanity_ship::ship_model::load_glb(&data, &sheet.plan, &sheet.order.hull_material).expect("its model");
    (sheet, model)
}

fn sheet(all: bool) -> std::cell::RefCell<Option<SpecSheet>> {
    let (ship, model) = made();
    let model = load::load("sheet.glb", &model).expect("the viewer reads it");
    std::cell::RefCell::new(Some(SpecSheet::with(Thing::WorldShip, "colony.name_mothership", ship.facts, Viewer::with_model("sheet.glb", model), all)))
}

/// THE APP'S OWN VIEWER READS THE SHIP'S MODEL, whole and to its size: its picture is the ship, with her leaves 31 km across.
#[test]
fn the_viewer_reads_the_ships_model_to_its_size() {
    let (ship, bytes) = made();
    let model = load::load("sheet.glb", &bytes).expect("the viewer reads it");
    let size = model.bounds.max - model.bounds.min;
    let long = ship.plan.figures.ship_length_m as f32;
    println!("{} triangles, {} KB, {size}", model.triangles, bytes.len() / 1024);
    // The open armor stands out before the bow farther than the mast, by less than a petal's length.
    assert!((0.0..2_720.0).contains(&(size.x - long)), "the model is {} m long, the ship {long}", size.x);
    assert!((29_000.0..33_000.0).contains(&size.y) && (29_000.0..33_000.0).contains(&size.z), "{size}: the open flower is 31 km across");
    // Since 2027-01-01 with the leaves and the armor (GitHub issue 220), and without what is finer than a pixel on the disc's back.
    assert!(model.triangles < 105_000, "{} triangles: too many for a picture this size", model.triangles);
}

/// The sheet as it opens on a desktop window, over the Colony page.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_spec_sheet() {
    let open = sheet(false);
    render_page_png("spec_sheet", 1600, 900, |ctx, theme, state| {
        crate::gui::pages::colony::draw(ctx, theme, state);
        draw_window(ctx, theme, &mut open.borrow_mut());
    });
}

/// With "More numbers" pressed, on a tall window.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_spec_sheet_more() {
    let open = sheet(true);
    render_page_png("spec_sheet_more", 1600, 900, |ctx, theme, state| {
        crate::gui::pages::colony::draw(ctx, theme, state);
        draw_window(ctx, theme, &mut open.borrow_mut());
    });
}

/// On a phone upright: the model over the rows.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_spec_sheet_phone() {
    let open = sheet(false);
    render_page_png_covered("spec_sheet_phone", PHONE_UPRIGHT.0, PHONE_UPRIGHT.1, 200.0, PHONE_BARS, |ctx, theme, state| {
        theme.touch_style(ctx);
        crate::gui::pages::colony::draw(ctx, theme, state);
        draw_window(ctx, theme, &mut open.borrow_mut());
    });
}
