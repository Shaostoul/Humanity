//! The Theme page's Maps and charts: the eight colours of the graphs, the maps' lines and names, and the
//! ready-made sets that keep them apart to color-blind eyes (gui/theme/eyes.rs, data/gui/looks/charts.json).
//!
//! The sample is drawn in a copy of the look as the chosen eyes see it, so a person who sees every colour
//! can check what others see, and the page says when two of the eight are too alike to them.

use egui::{Align2, Color32, FontId, Pos2, Rect, Sense, Shape, Stroke, Vec2};
use humanity_core::i18n::{t, t_dyn, tf};

use super::rows::{size, Look};
use crate::gui::theme::eyes::{self, Eyes};
use crate::gui::theme::{unmultiplied, Theme};
use crate::gui::widgets::candle_chart;
use crate::gui::widgets::line_graph::{self, Graph, Line};
use crate::gui::widgets::{self, Button, Hint};
use crate::gui::GuiState;

/// The least a half of the sample needs.
const HALF: f32 = 380.0;

/// Draw the part. True when a value was changed.
pub(super) fn draw(ui: &mut egui::Ui, theme: &mut Theme, state: &mut GuiState) -> bool {
    let look = Look::of(theme);
    let mut changed = false;
    look.card(ui, t("theme_page.charts.title"), t("theme_page.charts.note"), |ui| changed |= sets(ui, theme));
    let seen_by = &mut state.prefs.theme_page.eyes;
    look.card(ui, t("theme_page.charts.sample"), t("theme_page.charts.sample_note"), |ui| {
        look.named(ui, t("theme_page.charts.see_as"), Sense::hover(), |ui| {
            ui.horizontal_wrapped(|ui| {
                for eyes in Eyes::ALL {
                    let words = format!("theme_page.charts.eyes.{}", eyes.id());
                    if Button::secondary(t_dyn(&words)).hint_dyn(&format!("{words}_hint")).active(*seen_by == eyes).show(ui, theme) {
                        *seen_by = eyes;
                    }
                }
            });
        });
        ui.add_space(theme.spacing_sm);
        if let Some((a, b, _)) = eyes::closest(&theme.chart_colors(), *seen_by).filter(|c| c.2 < eyes::TOO_CLOSE) {
            look.warn(ui, theme, &tf("theme_page.charts.too_close", &[("a", &(a + 1)), ("b", &(b + 1))]));
            ui.add_space(theme.spacing_sm);
        }
        sample(ui, &theme.as_seen_by(*seen_by));
    });
    let seen = theme.as_seen_by(state.prefs.theme_page.eyes);
    let at = &mut state.prefs.theme_page.price;
    look.card(ui, t("theme_page.charts.price"), t("theme_page.charts.price_note"), |ui| price(ui, &seen, at));
    changed |= look.colors(ui, t("theme_page.charts.colors"), t("theme_page.charts.colors_note"), vec![
        (t("theme_page.colors.names.chart_1"), &mut theme.chart_1),
        (t("theme_page.colors.names.chart_2"), &mut theme.chart_2),
        (t("theme_page.colors.names.chart_3"), &mut theme.chart_3),
        (t("theme_page.colors.names.chart_4"), &mut theme.chart_4),
        (t("theme_page.colors.names.chart_5"), &mut theme.chart_5),
        (t("theme_page.colors.names.chart_6"), &mut theme.chart_6),
        (t("theme_page.colors.names.chart_7"), &mut theme.chart_7),
        (t("theme_page.colors.names.chart_8"), &mut theme.chart_8),
    ]);
    changed |= look.colors(ui, t("theme_page.charts.maps"), t("theme_page.charts.maps_note"), vec![
        (t("theme_page.colors.names.map_space"), &mut theme.map_space),
        (t("theme_page.colors.names.map_orbit_planet"), &mut theme.map_orbit_planet),
        (t("theme_page.colors.names.map_orbit_moon"), &mut theme.map_orbit_moon),
        (t("theme_page.colors.names.map_orbit_minor"), &mut theme.map_orbit_minor),
        (t("theme_page.colors.names.map_reference"), &mut theme.map_reference),
        (t("theme_page.colors.names.map_label"), &mut theme.map_label),
        (t("theme_page.colors.names.map_label_minor"), &mut theme.map_label_minor),
        (t("theme_page.colors.names.map_label_halo"), &mut theme.map_label_halo),
        (t("theme_page.colors.names.map_belt"), &mut theme.map_belt),
        (t("theme_page.colors.names.map_belt_outer"), &mut theme.map_belt_outer),
        (t("theme_page.colors.names.map_room_fill"), &mut theme.map_room_fill),
        (t("theme_page.colors.names.map_room_edge"), &mut theme.map_room_edge),
        (t("theme_page.colors.names.map_home_free"), &mut theme.map_home_free),
        (t("theme_page.colors.names.map_home_taken"), &mut theme.map_home_taken),
        (t("theme_page.colors.names.map_home_yours"), &mut theme.map_home_yours),
        (t("theme_page.colors.names.map_home_park"), &mut theme.map_home_park),
        (t("theme_page.colors.names.map_home_shared"), &mut theme.map_home_shared),
        (t("theme_page.colors.names.map_home_street"), &mut theme.map_home_street),
        (t("theme_page.colors.names.map_home_cloud"), &mut theme.map_home_cloud),
        (t("theme_page.colors.names.map_home_cloud_2"), &mut theme.map_home_cloud_2),
        (t("theme_page.colors.names.map_road_done"), &mut theme.map_road_done),
        (t("theme_page.colors.names.map_road_now"), &mut theme.map_road_now),
        (t("theme_page.colors.names.map_road_next"), &mut theme.map_road_next),
        (t("theme_page.colors.names.map_road_later"), &mut theme.map_road_later),
    ]);
    look.card(ui, t("theme_page.charts.map_sizes"), "", |ui| {
        changed |= look.slider(ui, t("theme_page.charts.map_orbit_width"), &mut theme.map_orbit_width, size("map_orbit_width"));
        changed |= look.slider(ui, t("theme_page.charts.map_label_size"), &mut theme.map_label_size, size("map_label_size"));
        changed |= look.percent(ui, t("theme_page.charts.map_room_fill_alpha"), &mut theme.map_room_fill_alpha, size("map_room_fill_alpha"));
    });
    changed
}

/// A button for the colours as the app comes with them, and one for each set. True when one was put on.
fn sets(ui: &mut egui::Ui, theme: &mut Theme) -> bool {
    let on = theme.color_set();
    let mut press = None;
    ui.horizontal_wrapped(|ui| {
        if Button::secondary(t("theme_page.charts.sets.own")).hint("theme_page.charts.sets.own_hint").active(on.is_none()).show(ui, theme) {
            press = Some(None);
        }
        for set in eyes::sets().iter() {
            let hint = format!("theme_page.charts.sets.{}_hint", set.id);
            // A set someone added to the file has no words of its own yet.
            let hint = if t_dyn(&hint) == hint { "theme_page.charts.sets.any_hint".to_string() } else { hint };
            if Button::secondary(&set.name).hint_dyn(&hint).active(on.as_ref() == Some(&set.id)).show(ui, theme) {
                press = Some(Some(set.id.clone()));
            }
        }
    });
    let Some(set) = press else { return false };
    theme.put_color_set(set.as_deref());
    true
}

/// A graph and a map, the eight colours by their numbers, and the four messages, on the page's own ground.
fn sample(ui: &mut egui::Ui, theme: &Theme) {
    egui::Frame::NONE.fill(theme.bg_panel()).corner_radius(theme.border_radius).inner_margin(theme.card_padding + 6.0).show(ui, |ui| {
        ui.set_width(ui.available_width());
        widgets::columns_or_stacked(ui, 2, HALF, |ui, column| if column == 0 { graph(ui, theme) } else { map(ui, theme) });
        ui.add_space(theme.spacing_sm);
        ui.horizontal_wrapped(|ui| {
            for (at, color) in theme.chart_colors().into_iter().enumerate() {
                let (rect, response) = ui.allocate_exact_size(Vec2::new(44.0, 26.0), Sense::hover());
                response.hint("theme_page.charts.swatch_hint");
                ui.painter().rect_filled(rect, 3.0, color);
                // The number in whichever of the two reads on it.
                let ink = if Theme::contrast(Color32::BLACK, color) >= Theme::contrast(Color32::WHITE, color) { Color32::BLACK } else { Color32::WHITE };
                ui.painter().text(rect.center(), Align2::CENTER_CENTER, at + 1, FontId::proportional(theme.font_size_small), ink);
            }
        });
        ui.add_space(theme.spacing_sm);
        ui.horizontal_wrapped(|ui| {
            for (words, color) in [
                ("theme_page.charts.good", theme.success()),
                ("theme_page.charts.careful", theme.warning()),
                ("theme_page.charts.wrong", theme.danger()),
                ("theme_page.charts.a_note", theme.info()),
            ] {
                ui.label(egui::RichText::new(t_dyn(words)).size(theme.font_size_body).strong().color(color));
                ui.add_space(theme.spacing_md);
            }
        });
    });
}

/// Eight lines over an hour, which cross each other as lines do. Nobody's readings: the card says so.
fn graph(ui: &mut egui::Ui, theme: &Theme) {
    let names: Vec<String> = (1..=8).map(|n| tf("theme_page.charts.line", &[("n", &n)])).collect();
    let height = |line: f32, x: f32| 20.0 + 9.0 * line + 11.0 * (x * 5.0 + line * 2.1).sin();
    let lines = theme.chart_colors().into_iter().enumerate();
    let g = Graph {
        lines: lines.map(|(at, colour)| Line { label: &names[at], colour, points: (0..=60).map(|m| (f64::from(m) * 60.0, height(at as f32, m as f32 / 60.0))).collect() }).collect(),
        span_s: 3600.0,
        now: 3600.0,
        height: 190.0,
        from_zero: true,
        value_words: &|v| format!("{v:.0}"),
        ago_words: &|_| t("theme_page.charts.hour_ago").to_string(),
        now_word: t("your_home.graph_now"),
        empty_words: "",
    };
    line_graph::show(ui, theme, &g);
    line_graph::legend(ui, theme, &g);
}

/// A made-up price over a month of hours and a day of 5 minutes, ending now, as the pages with prices draw it. The
/// website's twin is web/pages/theme-price.js.
fn price(ui: &mut egui::Ui, theme: &Theme, look: &mut candle_chart::Look) {
    use humanity_protocol::candles::made_up;
    const HOUR: i64 = 3_600;
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |since| since.as_secs() as i64);
    let month = 36 * 24 * HOUR;
    let (range, step) = look.wants(month);
    let all = if step < HOUR { made_up(step, 24 * HOUR / step, now) } else { made_up(HOUR, 24 * 30, now) };
    let shown = if range == 0 { all } else { all.from(now - range) }.gathered(step);
    let chart = candle_chart::Chart {
        label: t("theme_page.charts.price_of"),
        series: Ok(&shown),
        age: month,
        coins: 1_000_000.0,
        money: &|number| format!("${number}"),
        offset: &|at| crate::gui::pages::calendar::zone_offset(at * 1000),
    };
    candle_chart::show(ui, theme, "theme_price", look, &chart);
}

/// A star with its orbits, its belts and their names, and two rooms, as the maps draw them.
fn map(ui: &mut egui::Ui, theme: &Theme) {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 250.0), Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, t("theme_page.charts.map_sample")));
    response.hint("theme_page.charts.map_sample_hint");
    if !ui.is_rect_visible(rect) {
        return;
    }
    let p = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    p.rect_filled(rect, theme.border_radius, theme.map_space());
    let star = rect.left_center() + Vec2::new(rect.width() * 0.04, 0.0);
    let on = |radius: f32, turn: f32| star + Vec2::angled(turn) * radius;
    let ring = |radius: f32, color: Color32| p.circle_stroke(star, radius, Stroke::new(theme.map_orbit_width, color));
    // A step for each kind of line, the belts' dust between them.
    let step = (rect.width() * 0.105).clamp(24.0, 62.0);
    ring(step, theme.map_orbit_planet());
    ring(step * 2.0, theme.map_reference());
    for (at, color) in [(3.0, theme.map_belt()), (5.0, theme.map_belt_outer())] {
        for grain in 0..240 {
            let g = grain as f32;
            p.circle_filled(on(step * (at + 0.22 * (g * 2.4).sin()), -1.5 + g * 0.0125), 1.0, color);
        }
    }
    ring(step * 4.0, theme.map_orbit_minor());
    let planet = on(step * 1.0, -0.6);
    p.circle_stroke(planet, step * 0.34, Stroke::new(theme.map_orbit_width, theme.map_orbit_moon()));
    p.circle_filled(planet, 4.0, theme.text_strong());
    let named = |at: Pos2, words: &str, color: Color32, size: f32| {
        let font = FontId::proportional(size);
        for way in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
            p.text(at + way, Align2::LEFT_CENTER, words, font.clone(), theme.map_label_halo());
        }
        p.text(at, Align2::LEFT_CENTER, words, font, color);
    };
    let small = theme.map_label_size * 0.85;
    named(planet + Vec2::new(step * 0.34 + 4.0, -6.0), t("theme_page.charts.a_planet"), theme.map_label(), theme.map_label_size);
    named(on(step * 2.0, 0.55) + Vec2::new(5.0, 0.0), t("theme_page.charts.a_point"), theme.map_label_minor(), small);
    named(on(step * 3.0, -0.30) + Vec2::new(5.0, 0.0), t("theme_page.charts.rock"), theme.map_label_minor(), small);
    named(on(step * 5.0, 0.18) + Vec2::new(5.0, 0.0), t("theme_page.charts.ice"), theme.map_label_minor(), small);
    // Two rooms with a door between them.
    let [r, g, b, _] = unmultiplied(theme.map_room_fill());
    let fill = Color32::from_rgba_unmultiplied(r, g, b, (theme.map_room_fill_alpha.clamp(0.0, 1.0) * 255.0) as u8); // theme-exempt: the theme's own colour, as solid as the theme says
    let edge = Stroke::new(1.5_f32, theme.map_room_edge());
    let room = Rect::from_min_size(rect.right_bottom() - Vec2::new(104.0, 60.0), Vec2::new(48.0, 48.0));
    for r in [room, room.translate(Vec2::new(48.0, 0.0)).with_max_y(room.bottom() - 14.0)] {
        p.rect(r, 0.0, fill, edge, egui::StrokeKind::Middle);
    }
    p.add(Shape::line_segment([room.right_top() + Vec2::new(0.0, 12.0), room.right_top() + Vec2::new(0.0, 22.0)], Stroke::new(3.0_f32, theme.map_space())));
}
