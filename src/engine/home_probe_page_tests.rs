// Child of engine/home_probe.rs: the Ship status page (gui/pages/ship_status.rs) shows every number
// game_home_state reports (this file's parent, which the dev MCP's tool returns), read back from the
// text the page painted, headless. Here on the engine's side because the page is the gui's and the
// readings the engine's, and only the engine may reach both (the crate-layers lint). Each test was
// seen failing once; what it saw red is at the test.

use crate::gui::theme::load_theme;
use crate::gui::GuiState;

/// Every text the page painted, after three settled frames at a wall screen's 1280 x 720.
fn painted(gs: &mut GuiState) -> Vec<String> {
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
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 720.0))), ..Default::default() };
        last = Some(ctx.run_pass(input, |ctx| crate::gui::pages::ship_status::draw(ctx, &theme, gs)));
    }
    let mut found = Vec::new();
    for cs in &last.expect("three frames ran").shapes {
        visit(&cs.shape, &mut found);
    }
    found
}

/// THE PAGE SHOWS THE SAME NUMBERS GAME_HOME_STATE REPORTS: with every mirror set to its own
/// value, each of game_home_state's readings (engine/home_probe.rs `json`, which the dev MCP's tool
/// returns) is found in the words the page painted, written here by hand in the page's units (watts
/// as watts, watt-hours as kilowatt-hours, litres, percent, atmospheres, degrees), so a reading the
/// page leaves out, or shows from the wrong mirror, fails. And every reading game_home_state has is
/// in this table, so a reading added there without a place on the page fails too.
///
/// Seen red 2026-11-27 with the page leaving out the ship's metered totals: "the page does not
/// show /power/ship_drawn_wh as \"4.6 kWh\"".
#[test]
fn the_ship_status_page_shows_the_numbers_game_home_state_reports() {
    let mut gs = GuiState::default();
    gs.world.power_generation = 1234.0;
    gs.world.power_consumption = 567.0;
    gs.world.power_balance = 667.0;
    gs.world.power_battery_wh = 12345.0;
    gs.world.power_battery_capacity_wh = 20000.0;
    gs.world.power_autonomy_hours = 6.5;
    gs.world.power_ship.fed = true;
    gs.world.power_ship.drawn_w = 89.0;
    gs.world.power_ship.returned_w = 12.0;
    gs.world.power_ship.drawn_wh = 4560.0;
    gs.world.power_ship.returned_wh = 780.0;
    gs.world.water_production_lpm = 9.5;
    gs.world.water_demand_lpm = 10.3;
    gs.world.water_stored_l = 1500.0;
    gs.world.water_capacity_l = 2000.0;
    gs.world.water_days_autonomy = 13.2;
    gs.world.air_o2_pct = 20.9;
    gs.world.air_co2_pct = 0.04;
    gs.world.air_pressure_atm = 1.0;
    gs.world.air_temp_c = 21.5;
    gs.world.air_breathable = true;
    // Each game_home_state reading and the words it is shown as.
    let expected: &[(&str, &str)] = &[
        ("/power/generation_w", "1234 W"),
        ("/power/consumption_w", "567 W"),
        ("/power/balance_w", "+667 W"),
        ("/power/battery_wh", "12.3 of 20.0 kWh (62%)"),
        ("/power/battery_capacity_wh", "12.3 of 20.0 kWh (62%)"),
        ("/power/autonomy_hours", "6.5 hours"),
        ("/power/ship_fed", "Connected"),
        ("/power/ship_drawn_w", "89 W"),
        ("/power/ship_returned_w", "12 W"),
        ("/power/ship_drawn_wh", "4.6 kWh"),
        ("/power/ship_returned_wh", "0.8 kWh"),
        ("/water/production_lpm", "9.5 L a minute"),
        ("/water/demand_lpm", "10.3 L a minute"),
        ("/water/stored_l", "1500 of 2000 L"),
        ("/water/capacity_l", "1500 of 2000 L"),
        ("/water/days_autonomy", "13.2 days"),
        ("/air/o2_pct", "20.9%"),
        ("/air/co2_pct", "0.04%"),
        ("/air/pressure_atm", "1.00 atm"),
        ("/air/temp_c", "21.5 °C"),
        ("/air/breathable", "Breathable"),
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
        assert!(expected.iter().any(|(e, _)| e == p), "game_home_state reports {p}, which this test (and so the page) has no place for");
    }
    let texts = painted(&mut gs);
    for (pointer, words) in expected {
        assert!(probe.pointer(pointer).is_some(), "{pointer} is not a game_home_state reading");
        assert!(texts.iter().any(|t| t == words), "the page does not show {pointer} as {words:?}; it painted {texts:?}");
    }
}
