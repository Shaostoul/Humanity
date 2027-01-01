// Child of engine/home_probe.rs: Your home (gui/pages/your_home.rs, which took in the Ship status
// page on 2026-12-18) and Colony (gui/pages/colony.rs, which took the colony's meter from it on
// 2026-12-20) show every number game_home_state reports (this file's parent, which the dev MCP's
// tool returns), read back from the text each page painted, headless. Here on the engine's side
// because the page is the gui's and the readings the engine's, and only the engine may reach both
// (the crate-layers lint). Each test was seen failing once; what it saw red is at the test.

use humanity_core::hot_reload::data_store::DataStore;
use std::sync::Mutex;

use crate::gui::theme::load_theme;
use crate::gui::GuiState;

/// Which page shows a reading: Your home the home's own, Colony the colony's meter.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Page {
    YourHome,
    Colony,
}

/// Every text `page` painted, after three settled frames, 1280 points wide (a wall screen's width)
/// and tall enough that every widget is in sight (a label out of sight is not painted).
fn painted(gs: &mut GuiState, page: Page) -> Vec<String> {
    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    let theme = load_theme();
    theme.apply_to_egui(&ctx);
    fn visit(shape: &egui::Shape, out: &mut Vec<String>) {
        match shape {
            egui::Shape::Text(t) => out.push(t.galley.text().to_string()),
            egui::Shape::Vec(v) => v.iter().for_each(|s| visit(s, out)),
            _ => {}
        }
    }
    let mut last = None;
    for _ in 0..3 {
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 6000.0))), ..Default::default() };
        last = Some(ctx.run_pass(input, |ctx| match page {
            Page::YourHome => crate::gui::pages::your_home::draw(ctx, &theme, gs),
            Page::Colony => crate::gui::pages::colony::draw(ctx, &theme, gs),
        }));
    }
    let mut found = Vec::new();
    for cs in &last.expect("three frames ran").shapes {
        visit(&cs.shape, &mut found);
    }
    found
}

/// THE PAGES SHOW THE SAME NUMBERS GAME_HOME_STATE REPORTS: with every system's status set to its
/// own value (the DataStore slots the HUD's mirrors are copied from, engine/frame_cards.rs), the
/// mirrors filled from them as the frame does, and Your home's view built from them as
/// engine/home_view.rs builds it, each of game_home_state's readings (engine/home_probe.rs `json`,
/// which the dev MCP's tool returns) is found in the words its page painted, written here by hand in
/// the page's units (watts as watts, watt-hours as kilowatt-hours, litres, percent, atmospheres,
/// degrees), so a reading a page leaves out, or shows from the wrong system, fails. And every
/// reading game_home_state has is in this table, so a reading added there without a place on a
/// page fails too. Your home paints a reading as its own text (a figure, a row's value); Colony
/// paints the colony's meter inside its sentences, so there the words are found within a line.
///
/// Seen red 2026-11-27 (on the Ship status page) with the page leaving out the ship's metered
/// totals: "the page does not show /power/ship_drawn_wh as \"4.6 kWh\"". Moved to Your home on
/// 2026-12-18, when Ship status folded into it. Seen red again 2026-12-21, when Colony took the
/// colony's meter and this test still looked for it on the Home page: "the page does not show
/// /power/ship_fed as \"Connected\"".
#[test]
fn your_home_and_colony_show_the_numbers_game_home_state_reports() {
    use humanity_systems::atmosphere::{AirStatus, EnclosedSpace, HomeAir};
    use humanity_systems::electrical::{PowerStatus, ShipFeedReading};
    use humanity_systems::plumbing::WaterStatus;
    humanity_core::platform::device::set_phone_preview_here(Some(false));
    let mut data = DataStore::new();
    data.insert(
        "power_status",
        Mutex::new(PowerStatus {
            generation: 1234.0,
            consumption: 567.0,
            balance: 667.0,
            battery_wh: 12345.0,
            battery_capacity_wh: 20000.0,
            autonomy_hours: 6.5,
            ship: ShipFeedReading { fed: true, drawn_w: 89.0, returned_w: 12.0, drawn_wh: 4560.0, returned_wh: 780.0 },
        }),
    );
    data.insert(
        "water_status",
        Mutex::new(WaterStatus { production_lpm: 9.5, demand_lpm: 10.3, balance_lpm: -0.8, stored_l: 1500.0, capacity_l: 2000.0, days_autonomy: 13.2 }),
    );
    data.insert("air_status", Mutex::new(AirStatus { o2_pct: 20.9, co2_pct: 0.04, pressure_atm: 1.0, temp_c: 21.5, breathable: true }));
    let mut world = hecs::World::new();
    world.spawn((HomeAir::default(), EnclosedSpace::new_sealed(100.0)));
    let mut gs = GuiState::default();
    // The mirrors, as the frame copies them (engine/frame_cards.rs), for game_home_state.
    {
        let ps = *data.get::<Mutex<PowerStatus>>("power_status").unwrap().lock().unwrap();
        let ws = *data.get::<Mutex<WaterStatus>>("water_status").unwrap().lock().unwrap();
        let a = *data.get::<Mutex<AirStatus>>("air_status").unwrap().lock().unwrap();
        let w = &mut gs.world;
        (w.power_generation, w.power_consumption, w.power_balance) = (ps.generation, ps.consumption, ps.balance);
        (w.power_battery_wh, w.power_battery_capacity_wh, w.power_autonomy_hours, w.power_ship) = (ps.battery_wh, ps.battery_capacity_wh, ps.autonomy_hours, ps.ship);
        (w.water_production_lpm, w.water_demand_lpm, w.water_stored_l, w.water_capacity_l, w.water_days_autonomy) = (ws.production_lpm, ws.demand_lpm, ws.stored_l, ws.capacity_l, ws.days_autonomy);
        (w.air_o2_pct, w.air_co2_pct, w.air_pressure_atm, w.air_temp_c, w.air_breathable) = (a.o2_pct, a.co2_pct, a.pressure_atm, a.temp_c, a.breathable);
    }
    gs.homes.home_view = Some(humanity_systems::home_view::build(&world, &data, 0.0));
    // Each game_home_state reading, the page that shows it and the words it is shown as.
    use Page::{Colony, YourHome};
    let expected: &[(&str, Page, &str)] = &[
        ("/power/generation_w", YourHome, "1234 W"),
        ("/power/consumption_w", YourHome, "567 W"),
        ("/power/balance_w", YourHome, "+667 W"),
        ("/power/battery_wh", YourHome, "12.3 of 20.0 kWh (62%)"),
        ("/power/battery_capacity_wh", YourHome, "12.3 of 20.0 kWh (62%)"),
        ("/power/autonomy_hours", YourHome, "6.5 hours"),
        // Colony's line for a home on the colony's power; one not on it says "not tied to it".
        ("/power/ship_fed", Colony, "Your home draws 89 W"),
        ("/power/ship_drawn_w", Colony, "draws 89 W"),
        ("/power/ship_returned_w", Colony, "gives back 12 W"),
        ("/power/ship_drawn_wh", Colony, "drawn 4.6 kWh"),
        ("/power/ship_returned_wh", Colony, "given back 0.8 kWh"),
        ("/water/production_lpm", YourHome, "9.5 L a minute"),
        ("/water/demand_lpm", YourHome, "10.3 L a minute"),
        ("/water/stored_l", YourHome, "1500 of 2000 L"),
        ("/water/capacity_l", YourHome, "1500 of 2000 L"),
        ("/water/days_autonomy", YourHome, "13.2 days stored"),
        ("/air/o2_pct", YourHome, "20.9%"),
        ("/air/co2_pct", YourHome, "0.04%"),
        ("/air/pressure_atm", YourHome, "1.00 atm"),
        ("/air/temp_c", YourHome, "21.5 °C"),
        ("/air/breathable", YourHome, "Breathable"),
    ];
    // Every reading game_home_state has is in the table.
    let probe = super::json(&gs);
    let mut pointers = Vec::new();
    for (group, values) in probe.as_object().expect("an object") {
        for key in values.as_object().expect("a group").keys() {
            pointers.push(format!("/{group}/{key}"));
        }
    }
    for p in &pointers {
        assert!(expected.iter().any(|(e, _, _)| e == p), "game_home_state reports {p}, which this test (and so a page) has no place for");
    }
    let home = painted(&mut gs, YourHome);
    let colony = painted(&mut gs, Colony);
    humanity_core::platform::device::set_phone_preview_here(None);
    for (pointer, page, words) in expected {
        assert!(probe.pointer(pointer).is_some(), "{pointer} is not a game_home_state reading");
        let shown = match page {
            YourHome => home.iter().any(|t| t == words),
            Colony => colony.iter().any(|t| t.contains(words)),
        };
        let texts = if *page == YourHome { &home } else { &colony };
        assert!(shown, "{page:?} does not show {pointer} as {words:?}; it painted {texts:?}");
    }
}
