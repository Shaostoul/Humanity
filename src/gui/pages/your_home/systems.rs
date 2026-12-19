//! Your home's water, power, air and storage widgets (the dashboard, rungs D7 to D10, 2026-12-18;
//! docs/design/companion-play.md, "The dashboard").
//!
//! Each shows its figures as a picture first and words beside it, so the state reads across a room
//! and the words say it exactly (colour is never the only sign):
//! - WATER: the tanks as one tank, filled to what they hold, beside the made, used and stored
//!   figures and the days that lasts; then each kind of water machine's line (`water_lines`).
//! - POWER: the batteries as one battery, filled to their charge, beside the made, used, battery and
//!   ship figures; a pie of where the power made comes from (each kind of generator, the ship's
//!   feed) when there is more than one source; then each generator's and battery's line.
//! - AIR: each reading on its scale with the band where it is good (the scales and bands are the
//!   layout file's, from OSHA's and the space station's published figures), then each grow room's
//!   air in a table.
//! - STORAGE: the most-held things as bars, longest first, and how many more kinds there are.

use egui::{RichText, Ui, Vec2};

use humanity_core::i18n::{fill, t, t_marked, tf, tn};
use humanity_systems::home_view::HomeView;

use super::layout::{Band, Layout};
use super::{battery_pct, colour, counted, machine_name, rows, standing, water_lines, Domain, Standing, BATTERY_LOW_PCT};
use crate::gui::theme::Theme;
use crate::gui::widgets::level::{self, Shape};
use crate::gui::widgets::{self, band_bar, data_table, pie};
use crate::gui::GuiState;

/// A picture beside its words: `picture` drawn first, `words` to its right, or under it when the
/// card is too narrow for both. The words' room is counted in characters at the body size in use
/// (about 26: a row's name and its figure, "On the battery alone  33.2 hours"), so a phone's larger
/// words stack under the picture rather than run off the card.
fn beside(ui: &mut Ui, theme: &Theme, picture_w: f32, picture: impl FnOnce(&mut Ui), words: impl FnOnce(&mut Ui)) {
    if ui.available_width() >= picture_w + theme.spacing_md + theme.font_size_body * 26.0 {
        ui.horizontal_top(|ui| {
            picture(ui);
            ui.add_space(theme.spacing_md);
            ui.vertical(words);
        });
    } else {
        picture(ui);
        ui.add_space(theme.spacing_xs);
        words(ui);
    }
}

/// The water widget's body.
pub(super) fn water(ui: &mut Ui, theme: &Theme, state: &GuiState, view: &HomeView) {
    let w = &view.water;
    let (s, _) = standing(Domain::Water, view, state);
    let mut r = vec![
        (t("ship_status.making"), tf("ship_status.lpm", &[("n", &format!("{:.1}", w.making_lpm))])),
        (t("ship_status.using"), tf("ship_status.lpm", &[("n", &format!("{:.1}", w.using_lpm))])),
        (t("ship_status.stored"), tf("ship_status.litres_of", &[("n", &format!("{:.0}", w.stored_l)), ("cap", &format!("{:.0}", w.capacity_l))])),
    ];
    if w.capacity_l > 0.0 && w.using_lpm > 0.0 {
        r.push((t("your_home.lasts"), tf("your_home.days_stored", &[("n", &format!("{:.1}", w.days_left))])));
    }
    let tank = Vec2::new(theme.touch_target * 1.6, theme.touch_target * 2.4);
    beside(
        ui,
        theme,
        tank.x,
        |ui| {
            if w.capacity_l > 0.0 {
                level::show(ui, theme, Shape::Tank, tank, w.stored_l, w.capacity_l, colour(theme, s));
            }
        },
        |ui| rows(ui, theme, "water", &r),
    );
    for words in water_lines(state, w) {
        super::line(ui, theme, &words, theme.text_secondary());
    }
}

/// The power widget's body.
pub(super) fn power(ui: &mut Ui, theme: &Theme, state: &GuiState, view: &HomeView) {
    let p = &view.power;
    let kwh = |wh: f32| format!("{:.1}", wh / 1000.0);
    let mut r = vec![
        (t("ship_status.making"), tf("ship_status.watts", &[("n", &format!("{:.0}", p.making_w))])),
        (t("ship_status.using"), tf("ship_status.watts", &[("n", &format!("{:.0}", p.using_w))])),
    ];
    let pct = battery_pct(view);
    if let Some(pct) = pct {
        r.push((t("ship_status.battery"), fill(t_marked("ship_status.kwh_of"), &[("n", &kwh(p.battery_wh)), ("cap", &kwh(p.battery_capacity_wh)), ("pct", &format!("{pct:.0}"))])));
        r.push((t("ship_status.hours_left"), tf("ship_status.hours", &[("n", &format!("{:.1}", p.hours_left))])));
    }
    if let Some(ship) = &p.ship {
        r.push((t("ship_status.drawing"), tf("ship_status.watts", &[("n", &format!("{:.0}", ship.drawn_w))])));
        r.push((t("ship_status.returning"), tf("ship_status.watts", &[("n", &format!("{:.0}", ship.returned_w))])));
    }
    let battery = Vec2::new(theme.touch_target * 2.6, theme.touch_target * 1.2);
    beside(
        ui,
        theme,
        battery.x,
        |ui| {
            if let Some(pct) = pct {
                let s = if pct > BATTERY_LOW_PCT { Standing::Good } else { Standing::Act };
                level::show(ui, theme, Shape::Battery, battery, pct, 100.0, colour(theme, s));
            }
        },
        |ui| rows(ui, theme, "power", &r),
    );
    // Where the power made comes from, when it comes from more than one place.
    let palette = [theme.warning(), theme.info(), theme.success(), theme.accent(), theme.danger()];
    let mut slices: Vec<pie::PieSlice> = p
        .generators
        .iter()
        .filter(|g| g.watts > 0.0)
        .enumerate()
        .map(|(i, g)| pie::PieSlice::new(counted(state, &g.machine, g.count), f64::from(g.watts), tf("ship_status.watts", &[("n", &format!("{:.0}", g.watts))]), palette[i % palette.len()]))
        .collect();
    if let Some(ship) = p.ship.as_ref().filter(|s| s.drawn_w > 0.0) {
        let c = palette[slices.len() % palette.len()];
        slices.push(pie::PieSlice::new(t("your_home.ship_feed"), f64::from(ship.drawn_w), tf("ship_status.watts", &[("n", &format!("{:.0}", ship.drawn_w))]), c));
    }
    if slices.len() > 1 {
        ui.add_space(theme.spacing_sm);
        let spec = pie::PieSpec { title: t("your_home.power_from").to_string(), headline: tf("ship_status.watts", &[("n", &format!("{:.0}", slices.iter().map(|s| s.value).sum::<f64>()))]), slices, footer: String::new() };
        pie::pie(ui, theme, &spec);
    }
    for g in &p.generators {
        let mut words = vec![tf("your_home.running_of", &[("running", &g.running), ("n", &g.count)]), tf("ship_status.watts", &[("n", &format!("{:.0}", g.watts))])];
        if g.fuelled {
            words.push(tn("your_home.fuel_units", i64::from(g.fuel_units), &[]));
        }
        super::line(ui, theme, &format!("{}: {}", machine_name(state, &g.machine), words.join(", ")), theme.text_secondary());
    }
    for b in &p.batteries {
        let pct = if b.capacity_wh > 0.0 { b.charge_wh / b.capacity_wh * 100.0 } else { 0.0 };
        let words = fill(t_marked("ship_status.kwh_of"), &[("n", &kwh(b.charge_wh)), ("cap", &kwh(b.capacity_wh)), ("pct", &format!("{pct:.0}"))]);
        widgets::glossary_words(ui, theme, &format!("{}: {words}", counted(state, &b.machine, b.count)), theme.font_size_body, theme.text_secondary());
    }
    if p.generators.iter().any(|g| g.fuelled) {
        super::hands(ui, theme, "your_home.hands_fuel");
    }
}

/// One air reading: its name and value in words (saying whether it is in its good band), and the
/// bar of its scale with the band and a mark.
fn reading(ui: &mut Ui, theme: &Theme, name: &str, value: f32, words: String, band: &Band) {
    let good = band_bar::inside(value, band.good);
    let (s, state) = if good { (Standing::Good, t("your_home.air_in_band")) } else { (Standing::Watch, t("your_home.air_out_of_band")) };
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(name).size(theme.font_size_body).color(theme.text_secondary()));
        widgets::glossary_line(ui, theme, &words, theme.font_size_body, theme.text_primary());
        ui.label(RichText::new(state).size(theme.font_size_small).color(colour(theme, s)));
    });
    band_bar::show(ui, theme, value, band.scale, band.good, theme.success().gamma_multiply(0.45), colour(theme, s));
    ui.add_space(theme.spacing_xs);
}

/// The air widget's body.
pub(super) fn air(ui: &mut Ui, theme: &Theme, view: &HomeView, layout: &Layout) {
    let a = &view.air;
    if a.known {
        let b = &layout.air;
        reading(ui, theme, t("ship_status.oxygen"), a.o2_pct, tf("ship_status.percent", &[("n", &format!("{:.1}", a.o2_pct))]), &b.oxygen);
        reading(ui, theme, t("ship_status.co2"), a.co2_pct, tf("ship_status.percent", &[("n", &format!("{:.2}", a.co2_pct))]), &b.co2);
        reading(ui, theme, t("ship_status.pressure"), a.pressure_atm, fill(t_marked("ship_status.atm"), &[("n", &format!("{:.2}", a.pressure_atm))]), &b.pressure);
        reading(ui, theme, t("ship_status.temperature"), a.temp_c, tf("ship_status.celsius", &[("n", &format!("{:.1}", a.temp_c))]), &b.temperature);
    } else {
        super::line(ui, theme, t("your_home.air_ship_detail"), theme.text_secondary());
    }
    if a.rooms.is_empty() {
        return;
    }
    ui.add_space(theme.spacing_sm);
    let columns = [
        data_table::Column::new(t("your_home.room"), 2.0, 110.0),
        data_table::Column::new(t("ship_status.temperature"), 1.0, 70.0),
        data_table::Column::new(t("your_home.humidity"), 1.0, 70.0),
        data_table::Column::new(t("ship_status.co2"), 1.0, 70.0),
    ];
    data_table::show(ui, theme, "your_home_rooms", &columns, a.rooms.len(), |ui, row, col| {
        let r = &a.rooms[row];
        let text = match col {
            0 => {
                if r.tent {
                    tf("your_home.room_tent", &[("name", &r.name)])
                } else {
                    r.name.clone()
                }
            }
            1 => tf("ship_status.celsius", &[("n", &format!("{:.1}", r.temp_c))]),
            2 => tf("ship_status.percent", &[("n", &format!("{:.0}", r.rh_pct))]),
            _ => r.co2_ppm.map(|ppm| tf("your_home.ppm", &[("n", &format!("{ppm:.0}"))])).unwrap_or_default(),
        };
        data_table::text_cell(ui, theme, &text, theme.text_primary(), col == 0);
    });
}

/// The storage widget's body: the most-held things as bars against the most held.
pub(super) fn storage(ui: &mut Ui, theme: &Theme, view: &HomeView) {
    let st = &view.storage;
    if st.items == 0 {
        super::line(ui, theme, t("your_home.storage_empty_detail"), theme.text_secondary());
        return;
    }
    let most = st.top.iter().map(|i| i.count).max().unwrap_or(1).max(1);
    for item in &st.top {
        ui.horizontal(|ui| {
            let name_w = (ui.available_width() * 0.42).max(90.0);
            ui.allocate_ui(Vec2::new(name_w, theme.font_size_body * 1.4), |ui| {
                ui.set_width(name_w);
                ui.add(egui::Label::new(RichText::new(&item.name).size(theme.font_size_body).color(theme.text_primary())).truncate());
            });
            let count = item.count.to_string();
            let count_w = theme.font_size_body * 0.6 * (count.len() as f32 + 1.0);
            let bar_w = (ui.available_width() - count_w - theme.spacing_sm).max(theme.spacing_md);
            let h = theme.spacing_sm.max(8.0);
            let (rect, _) = ui.allocate_exact_size(Vec2::new(bar_w, h), egui::Sense::hover());
            let r = egui::CornerRadius::same((h / 2.0).round() as u8);
            ui.painter().rect_filled(rect, r, theme.slider_track());
            let f = item.count as f32 / most as f32;
            ui.painter().rect_filled(egui::Rect::from_min_size(rect.min, Vec2::new(rect.width() * f, h)), r, theme.accent());
            ui.label(RichText::new(count).size(theme.font_size_body).color(theme.text_secondary()));
        });
    }
    let more = st.kinds as usize - st.top.len().min(st.kinds as usize);
    if more > 0 {
        super::line(ui, theme, &tn("your_home.stored_more", more as i64, &[]), theme.text_muted());
    }
    super::hands(ui, theme, "your_home.hands_storage");
}
