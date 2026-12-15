//! SHIP STATUS (in-world screens rung 3, the control room, 2026-11-27; docs/design/in-world-screens.md
//! section 6): the home's power, water and air as its machines report them now, and its tie to the
//! ship's reactor, on one page made to be read across a room from a wall screen.
//!
//! WHY A PAGE. The design: "The ship's status has no page of its own yet (the HUD's home systems line,
//! power, water and air, is its seed, game_home_state reads the same numbers); a page for it is part
//! of this rung". The bedroom's screen wall shows it beside the game's other pages (the operator,
//! 2026-11-21: "We can treat the bedroom as the battlestation/command center for one player").
//!
//! THE NUMBERS are the GuiState mirrors lib.rs fills each frame from the simulation's power, water
//! and air status (engine/frame_cards.rs), the same ones the HUD's power line, the Home page's live
//! cards and the dev IPC's `home_systems` block read (engine/home_probe.rs, which the dev MCP's
//! `game_home_state` returns). One source, so a wall, the HUD and an AI session never disagree; the
//! test beside this file renders the page and finds every number game_home_state reports on it.
//!
//! WHAT IT IS NOT: the Home page explains how each figure is worked out (the loops, the machines,
//! the ideal design); this page is the glance, with a button to the Home page for the why.
//!
//! WEB: none. It is game state, read from the running world on this computer, and no game runs in a
//! browser (the Quests and Home pages' rule); docs/PAGES.md says so on its row.

use egui::{Frame, RichText, ScrollArea};
use humanity_core::i18n::{fill, t, t_marked, tf};

use crate::gui::theme::Theme;
use crate::gui::widgets::{self, cards};
use crate::gui::{GuiPage, GuiState};

/// The battery charge under which the power card says the battery is low: the HUD's battery line
/// turns red at the same share (pages/hud.rs).
const BATTERY_LOW_PCT: f32 = 20.0;
/// Days of stored water under which a home using more than it makes is running short.
const WATER_SHORT_DAYS: f32 = 1.0;

/// A system's state in words and the theme colour that goes with them (never the colour alone).
#[derive(Debug, Clone, Copy, PartialEq)]
enum State {
    Good,
    Watch,
    Act,
}

fn state_colour(theme: &Theme, s: State) -> egui::Color32 {
    match s {
        State::Good => theme.success(),
        State::Watch => theme.warning(),
        State::Act => theme.danger(),
    }
}

/// The power card's state and its words.
fn power_state(gs: &GuiState) -> (State, &'static str) {
    let soc = battery_pct(gs);
    if gs.world.power_balance >= 0.0 {
        (State::Good, t("ship_status.power_ok"))
    } else if gs.world.power_ship.fed {
        (State::Good, t("ship_status.power_ship"))
    } else if soc.is_none_or(|p| p > BATTERY_LOW_PCT) {
        (State::Watch, t("ship_status.power_battery"))
    } else {
        (State::Act, t("ship_status.power_low"))
    }
}

/// The water card's state and its words.
fn water_state(gs: &GuiState) -> (State, &'static str) {
    if gs.world.water_production_lpm >= gs.world.water_demand_lpm {
        (State::Good, t("ship_status.water_ok"))
    } else if gs.world.water_days_autonomy >= WATER_SHORT_DAYS {
        (State::Watch, t("ship_status.water_store"))
    } else {
        (State::Act, t("ship_status.water_short"))
    }
}

/// The battery's charge in percent, None with no battery.
fn battery_pct(gs: &GuiState) -> Option<f32> {
    (gs.world.power_battery_capacity_wh > 0.0).then(|| (gs.world.power_battery_wh / gs.world.power_battery_capacity_wh * 100.0).clamp(0.0, 100.0))
}

/// Whether the world's machines report anything: all zero means no world is running (the page
/// opened from the app before entering the world), which the page says rather than showing zeros as
/// though they were readings.
fn running(gs: &GuiState) -> bool {
    gs.world.power_generation != 0.0
        || gs.world.power_consumption != 0.0
        || gs.world.power_battery_capacity_wh != 0.0
        || gs.world.water_capacity_l != 0.0
        || gs.world.water_demand_lpm != 0.0
        || gs.world.air_pressure_atm != 0.0
}

/// One reading: its label and its value in words, either carrying glossary marks (`t_marked`; the
/// card draws both with `widgets::glossary_line`, so a marked term opens its card).
type Row = (&'static str, String);

fn power_rows(gs: &GuiState) -> Vec<Row> {
    let ship = gs.world.power_ship;
    let kwh = |wh: f32| format!("{:.1}", wh / 1000.0);
    let mut rows = vec![
        (t("ship_status.making"), tf("ship_status.watts", &[("n", &format!("{:.0}", gs.world.power_generation))])),
        (t("ship_status.using"), tf("ship_status.watts", &[("n", &format!("{:.0}", gs.world.power_consumption))])),
    ];
    if let Some(pct) = battery_pct(gs) {
        rows.push((
            t("ship_status.battery"),
            fill(t_marked("ship_status.kwh_of"), &[("n", &kwh(gs.world.power_battery_wh)), ("cap", &kwh(gs.world.power_battery_capacity_wh)), ("pct", &format!("{pct:.0}"))]),
        ));
    }
    rows.push((t("ship_status.hours_left"), tf("ship_status.hours", &[("n", &format!("{:.1}", gs.world.power_autonomy_hours))])));
    rows.push((t_marked("ship_status.reactor"), t(if ship.fed { "ship_status.reactor_on" } else { "ship_status.reactor_off" }).to_string()));
    rows.push((t("ship_status.drawing"), tf("ship_status.watts", &[("n", &format!("{:.0}", ship.drawn_w))])));
    rows.push((t("ship_status.returning"), tf("ship_status.watts", &[("n", &format!("{:.0}", ship.returned_w))])));
    // The ship's meter: what the home has drawn and given back in all.
    rows.push((t("ship_status.drawn_total"), fill(t_marked("ship_status.kwh"), &[("n", &kwh(ship.drawn_wh as f32))])));
    rows.push((t("ship_status.returned_total"), fill(t_marked("ship_status.kwh"), &[("n", &kwh(ship.returned_wh as f32))])));
    rows
}

fn water_rows(gs: &GuiState) -> Vec<Row> {
    vec![
        (t("ship_status.making"), tf("ship_status.lpm", &[("n", &format!("{:.1}", gs.world.water_production_lpm))])),
        (t("ship_status.using"), tf("ship_status.lpm", &[("n", &format!("{:.1}", gs.world.water_demand_lpm))])),
        (t("ship_status.stored"), tf("ship_status.litres_of", &[("n", &format!("{:.0}", gs.world.water_stored_l)), ("cap", &format!("{:.0}", gs.world.water_capacity_l))])),
    ]
}

fn air_rows(gs: &GuiState) -> Vec<Row> {
    vec![
        (t("ship_status.oxygen"), tf("ship_status.percent", &[("n", &format!("{:.1}", gs.world.air_o2_pct))])),
        (t("ship_status.co2"), tf("ship_status.percent", &[("n", &format!("{:.2}", gs.world.air_co2_pct))])),
        (t("ship_status.pressure"), fill(t_marked("ship_status.atm"), &[("n", &format!("{:.2}", gs.world.air_pressure_atm))])),
        (t("ship_status.temperature"), tf("ship_status.celsius", &[("n", &format!("{:.1}", gs.world.air_temp_c))])),
    ]
}

/// The page.
pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    ctx.root_ui(|root| egui::CentralPanel::default().frame(Frame::NONE.fill(theme.bg_panel()).inner_margin(16.0)).show(root, |ui| {
        ScrollArea::vertical().id_salt("ship_status_page").auto_shrink([false, false]).show(ui, |ui| {
            draw_page(ui, theme, state);
        });
    }));
}

fn draw_page(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(t("ship_status.title")).size(theme.font_size_title).strong().color(theme.text_primary()));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if widgets::Button::secondary(t("ship_status.open_home")).hint("ship_status.open_home_hint").show(ui, theme) {
                state.go(GuiPage::Homes, crate::gui::How::From);
            }
        });
    });
    widgets::glossary_words(ui, theme, t_marked("ship_status.lead"), theme.font_size_small, theme.text_muted());
    ui.add_space(theme.spacing_md);
    if !running(state) {
        // A phone never enters the world (Android rung A1), so "while you are in the world" would
        // promise numbers that never come: it says what the world needs and what works instead,
        // as Play's page does (CLAUDE.md's hardware-notice rule; 2026-11-28, BUG-419).
        use humanity_core::platform::device::{self, Capability};
        if device::has(Capability::World3d) {
            ui.label(RichText::new(t("ship_status.not_running")).size(theme.font_size_body).color(theme.text_secondary()));
        } else {
            widgets::alert(ui, theme, widgets::AlertKind::Info, t(device::notice_key(Capability::World3d)));
        }
        return;
    }
    let gs: &GuiState = state;
    cards::Grid::new("ship_status_cards").min_width(340.0).max_columns(3).show(ui, theme, 3, |ui, i| match i {
        0 => {
            let (s, words) = power_state(gs);
            let net = format!("{:+.0}", gs.world.power_balance);
            card(ui, theme, t("ship_status.power"), s, words, &tf("ship_status.watts", &[("n", &net)]), t("ship_status.balance"), &power_rows(gs));
            if let Some(pct) = battery_pct(gs) {
                cards::gauge(ui, theme, pct, 100.0, state_colour(theme, if pct > BATTERY_LOW_PCT { State::Good } else { State::Act }));
            }
        }
        1 => {
            let (s, words) = water_state(gs);
            let days = tf("ship_status.days", &[("n", &format!("{:.1}", gs.world.water_days_autonomy))]);
            card(ui, theme, t("ship_status.water"), s, words, &days, t("ship_status.days_left"), &water_rows(gs));
            cards::gauge(ui, theme, gs.world.water_stored_l, gs.world.water_capacity_l, state_colour(theme, s));
        }
        _ => {
            let s = if gs.world.air_breathable { State::Good } else { State::Act };
            let words = t(if gs.world.air_breathable { "ship_status.air_ok" } else { "ship_status.air_bad" });
            let o2 = tf("ship_status.percent", &[("n", &format!("{:.1}", gs.world.air_o2_pct))]);
            card(ui, theme, t("ship_status.air"), s, words, &o2, t("ship_status.oxygen"), &air_rows(gs));
        }
    });
}

/// One system's card: its name and state, its main figure large with what it is under it, then its
/// readings as label and value.
#[allow(clippy::too_many_arguments)]
fn card(ui: &mut egui::Ui, theme: &Theme, title: &str, s: State, words: &str, figure: &str, figure_is: &str, rows: &[Row]) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).size(theme.font_size_heading).strong().color(theme.text_primary()));
        cards::status_badge(ui, theme, words, state_colour(theme, s));
    });
    ui.label(RichText::new(figure).size(theme.font_size_title * 1.6).strong().color(state_colour(theme, s)));
    ui.label(RichText::new(figure_is).size(theme.font_size_small).color(theme.text_muted()));
    ui.add_space(theme.spacing_sm);
    egui::Grid::new(("ship_status_rows", title)).num_columns(2).spacing([theme.spacing_md, theme.spacing_xs]).show(ui, |ui| {
        for (label, value) in rows {
            widgets::glossary_line(ui, theme, label, theme.font_size_body, theme.text_secondary());
            widgets::glossary_line(ui, theme, value, theme.font_size_body, theme.text_primary());
            ui.end_row();
        }
    });
    ui.add_space(theme.spacing_sm);
}

#[cfg(test)]
#[path = "ship_status_tests.rs"]
mod tests;
