//! Your home's water, power, air and storage widgets (the dashboard, rungs D7 to D12, 2026-12-18;
//! docs/design/companion-play.md, "The dashboard"). Since 2026-12-18 they are also the ship's
//! status: the Ship status page folded in here (the operator: "What if we combine them into one
//! chart? Like ship power and home power? How could we condense their information without losing
//! the legibility?"), so the home's tie to the ship's power is one picture with the home's own.
//!
//! Each shows its figures as a picture first and words beside it, so the state reads across a room
//! and the words say it exactly (colour is never the only sign):
//! - POWER: the three figures that matter large (made, used, the balance); one flow chart of where
//!   the power comes from (each kind of generator, the ship's feed, the battery) and where it goes
//!   (the home's loads, the battery, back to the ship), each band as wide as its watts; the
//!   batteries as one battery beside the battery and the ship's meter; a line of each over time;
//!   then each generator's and battery's line.
//! - WATER: made, used and how long the store lasts, large; the flow from each maker, inlet and air
//!   handler to the home's use and the tanks; the tanks as one tank, filled to what they hold; the
//!   store over time; then each kind of water machine's line (`water_lines`).
//! - AIR: each reading on its scale with the band where it is good (the scales and bands are the
//!   layout file's, from OSHA's and the space station's published figures), the oxygen and carbon
//!   dioxide over time, then each grow room's air in a table.
//! - STORAGE: the most-held things as bars, longest first, and how many more kinds there are.
//!
//! The graphs read `GuiState.homes.home_history` (home_view/history.rs, a sample every ten game
//! seconds while the world runs); the span they show is one choice for the page, from the layout
//! file's `graph_minutes`.

use egui::{Color32, RichText, Ui, Vec2};

use humanity_core::i18n::{fill, t, t_marked, tf, tn};
use humanity_systems::home_view::history::Sample;
use humanity_systems::home_view::{HomeView, Power};

use super::layout::{Band, Layout};
use super::{battery_pct, colour, counted, lpm_text, machine_name, rows, standing, water_inlet_name, water_lines, Domain, Standing, BATTERY_LOW_PCT};
use crate::gui::theme::Theme;
use crate::gui::widgets::flow::{self, End};
use crate::gui::widgets::level::{self, Shape};
use crate::gui::widgets::line_graph::{self, Graph, Line};
use crate::gui::widgets::view_toggle::{self, Choice, Picture};
use crate::gui::widgets::{self, band_bar, data_table};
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

/// The figures that matter most, large, side by side: each its name small above its value. The
/// card's gauge strip, read across a room. Each figure gets a cell as wide as the widest, as many
/// to a row as fit, so a phone's narrow card puts them under each other rather than past its edge.
fn figures(ui: &mut Ui, theme: &Theme, items: &[(&str, String, Color32)]) {
    let big = egui::FontId::proportional(theme.font_size_heading * 1.25);
    let small = egui::FontId::proportional(theme.font_size_small);
    let cell = items
        .iter()
        .map(|(name, value, _)| {
            let w = |s: &str, f: &egui::FontId| ui.fonts_mut(|fo| fo.layout_no_wrap(s.to_string(), f.clone(), Color32::WHITE).size().x);
            w(name, &small).max(w(value, &big))
        })
        .fold(0.0, f32::max);
    let gap = theme.spacing_md;
    let avail = ui.available_width();
    let per_row = (((avail + gap) / (cell + gap)).floor() as usize).clamp(1, items.len().max(1));
    let cell_w = ((avail + gap) / per_row as f32 - gap).max(cell);
    for row in items.chunks(per_row) {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (name, value, ink) in row {
                ui.allocate_ui_with_layout(Vec2::new(cell_w, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                    ui.set_width(cell_w);
                    ui.label(RichText::new(*name).size(theme.font_size_small).color(theme.text_muted()));
                    ui.label(RichText::new(value).font(big.clone()).strong().color(*ink));
                });
            }
        });
    }
    ui.add_space(theme.spacing_sm);
}

/// Watts in words: "1234 W", and from 10 kW up "69.3 kW" (a graph's marks stay short).
fn watts(w: f32) -> String {
    if w.abs() >= 10_000.0 {
        tf("your_home.stat_kw", &[("n", &format!("{:.1}", w / 1000.0))])
    } else {
        tf("home_systems.watts", &[("n", &format!("{w:.0}"))])
    }
}

/// A span of game seconds in words: minutes under an hour, hours under a day, else days.
pub(super) fn span_words(secs: f64) -> String {
    let min = (secs / 60.0).round() as i64;
    if min < 60 || min % 60 != 0 {
        tn("your_home.span_minutes", min, &[])
    } else if min < 1440 || min % 1440 != 0 {
        tn("your_home.span_hours", min / 60, &[])
    } else {
        tn("your_home.span_days", min / 1440, &[])
    }
}

/// The page's one span choice for its graphs, kept while the app runs (the layout's
/// `graph_start` until one is picked).
fn span_id() -> egui::Id {
    egui::Id::unique("your_home_graph_span")
}

/// A graph's heading and the span toggle beside it; returns the span chosen, game seconds.
fn graph_heading(ui: &mut Ui, theme: &Theme, layout: &Layout, salt: &str) -> f64 {
    let first = layout.graph_minutes.iter().position(|m| *m == layout.graph_start).unwrap_or(0);
    let mut chosen = ui.data(|d| d.get_temp::<usize>(span_id())).unwrap_or(first).min(layout.graph_minutes.len().saturating_sub(1));
    let words: Vec<String> = layout.graph_minutes.iter().map(|m| span_words(f64::from(*m) * 60.0)).collect();
    let choices: Vec<Choice> = words.iter().map(|w| Choice { word: w, hint: "your_home.span_hint", picture: Picture::None }).collect();
    ui.add_space(theme.spacing_sm);
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(t("your_home.graph_title")).size(theme.font_size_body).strong().color(theme.text_secondary()));
        ui.add_space(theme.spacing_sm);
        if view_toggle::show_choices(ui, theme, ("your_home_span", salt), &choices, &mut chosen) {
            ui.data_mut(|d| d.insert_temp(span_id(), chosen));
        }
    });
    layout.graph_minutes.get(chosen).map_or(3600.0, |m| f64::from(*m) * 60.0)
}

/// One line of a graph: its name, its colour and the reading it draws from each sample.
type Reading<'a> = (&'a str, Color32, fn(&Sample) -> f32);

fn ln(label: &str, colour: Color32, read: fn(&Sample) -> f32) -> Reading<'_> {
    (label, colour, read)
}

/// One graph of the home's record: `lines` (each a name, a colour and the reading it draws), over
/// the span chosen, `height` points tall, its values in `words`, with its legend under it.
#[allow(clippy::too_many_arguments)]
fn graph(ui: &mut Ui, theme: &Theme, state: &GuiState, span_s: f64, height: f32, from_zero: bool, words: &dyn Fn(f32) -> String, lines: &[Reading]) {
    let history = &state.homes.home_history;
    let now = history.newest_t().unwrap_or(0.0);
    let g = Graph {
        lines: lines.iter().map(|(label, colour, read)| Line { label: *label, colour: *colour, points: history.last(span_s).map(|s| (s.t, read(s))).collect() }).collect(),
        span_s,
        now,
        height,
        from_zero,
        value_words: words,
        ago_words: &|secs| tf("your_home.graph_ago", &[("span", &span_words(secs))]),
        now_word: t("your_home.graph_now"),
        empty_words: t("your_home.graph_empty"),
    };
    line_graph::show(ui, theme, &g);
    line_graph::legend(ui, theme, &g);
}

/// The water widget's body.
pub(super) fn water(ui: &mut Ui, theme: &Theme, state: &GuiState, view: &HomeView, layout: &Layout) {
    let w = &view.water;
    let (s, _) = standing(Domain::Water, view, state);
    let lpm = |n: f32| tf("home_systems.lpm", &[("n", &lpm_text(n))]);
    let mut big = vec![(t("home_systems.making"), lpm(w.making_lpm), theme.text_primary()), (t("home_systems.using"), lpm(w.using_lpm), theme.text_primary())];
    if w.capacity_l > 0.0 && w.using_lpm > 0.0 {
        big.push((t("your_home.lasts"), tf("your_home.days_stored", &[("n", &format!("{:.1}", w.days_left))]), colour(theme, s)));
    }
    figures(ui, theme, &big);
    water_flow(ui, theme, state, view);
    let r = vec![(t("home_systems.stored"), tf("home_systems.litres_of", &[("n", &format!("{:.0}", w.stored_l)), ("cap", &format!("{:.0}", w.capacity_l))]))];
    let tank = Vec2::new(theme.touch_target * 1.6, theme.touch_target * 2.4);
    if w.capacity_l > 0.0 {
        ui.add_space(theme.spacing_sm);
        beside(ui, theme, tank.x, |ui| level::show(ui, theme, Shape::Tank, tank, w.stored_l, w.capacity_l, colour(theme, s)), |ui| rows(ui, theme, "water", &r));
        let span = graph_heading(ui, theme, layout, "water");
        let litres = |n: f32| tf("your_home.litres", &[("n", &format!("{n:.0}"))]);
        graph(ui, theme, state, span, theme.touch_target * 2.2, true, &litres, &[ln(t("your_home.line_stored"), theme.chart_colors()[0], |s| s.water_l)]);
    }
    ui.add_space(theme.spacing_xs);
    for words in water_lines(state, w) {
        super::line(ui, theme, &words, theme.text_secondary());
    }
}

/// Some of the theme's chart colours, by their places among the eight.
fn chart_order<const N: usize>(theme: &Theme, of: [usize; N]) -> [Color32; N] {
    let all = theme.chart_colors();
    of.map(|at| all[at])
}

/// Where the home's water comes from and goes: each maker, each tank's inlet from outside and each
/// air handler's coils on the left; the home's use, and the tanks filling, on the right (or the
/// tanks on the left, emptying, when the home uses more than comes in). A machine that draws water
/// and sends it on changed (a heater) is in both of plumbing's totals, so it is in neither side here.
fn water_flow(ui: &mut Ui, theme: &Theme, state: &GuiState, view: &HomeView) {
    let w = &view.water;
    let lpm = |n: f32| tf("home_systems.lpm", &[("n", &lpm_text(n))]);
    let [tanks, _, _, home, ..] = theme.chart_colors();
    let palette = chart_order(theme, [2, 6, 7, 4]);
    let mut sources: Vec<End> = Vec::new();
    for f in w.makers.iter().filter(|f| f.lpm > 0.0) {
        sources.push(End::new(machine_name(state, &f.machine), f.lpm, lpm(f.lpm), palette[sources.len() % palette.len()]));
    }
    for f in w.tanks.iter().filter(|f| f.inflow_lpm > 0.0) {
        let name = water_inlet_name(state, &f.machine).unwrap_or_else(|| counted(state, &f.machine, f.count));
        sources.push(End::new(name, f.inflow_lpm, lpm(f.inflow_lpm), palette[sources.len() % palette.len()]));
    }
    for f in w.from_air.iter().filter(|f| f.lpm > 0.0) {
        sources.push(End::new(counted(state, &f.machine, f.count), f.lpm, lpm(f.lpm), palette[sources.len() % palette.len()]));
    }
    let treated: f32 = w.treats.iter().map(|f| f.lpm).sum();
    let used = (w.using_lpm - treated).max(0.0);
    let came_in: f32 = sources.iter().map(|e| e.value).sum();
    let net = came_in - used;
    let mut sinks = vec![End::new(t("your_home.used_here"), used, lpm(used), home)];
    if net > 0.005 && w.capacity_l > 0.0 && w.stored_l < w.capacity_l {
        sinks.push(End::new(t("your_home.into_tanks"), net, lpm(net), tanks));
    } else if net > 0.005 {
        sinks.push(End::new(t("your_home.spare_water"), net, lpm(net), theme.text_muted()));
    } else if net < -0.005 && w.stored_l > 0.0 {
        sources.push(End::new(t("your_home.from_tanks"), -net, lpm(-net), tanks));
    }
    flow::show(ui, theme, &sources, t("your_home.flow_middle"), &sinks);
}

/// The power widget's body.
pub(super) fn power(ui: &mut Ui, theme: &Theme, state: &GuiState, view: &HomeView, layout: &Layout) {
    let p = &view.power;
    let kwh = |wh: f32| format!("{:.1}", wh / 1000.0);
    let balance = tf("home_systems.watts", &[("n", &format!("{:+.0}", p.balance_w))]);
    let ink = balance_ink(theme, p);
    figures(
        ui,
        theme,
        &[
            (t("home_systems.making"), tf("home_systems.watts", &[("n", &format!("{:.0}", p.making_w))]), theme.text_primary()),
            (t("home_systems.using"), tf("home_systems.watts", &[("n", &format!("{:.0}", p.using_w))]), theme.text_primary()),
            (t("home_systems.balance"), balance, ink),
        ],
    );
    power_flow(ui, theme, state, view);
    let mut r = Vec::new();
    let pct = battery_pct(view);
    if let Some(pct) = pct {
        r.push((t("home_systems.battery"), fill(t_marked("home_systems.kwh_of"), &[("n", &kwh(p.battery_wh)), ("cap", &kwh(p.battery_capacity_wh)), ("pct", &format!("{pct:.0}"))])));
        r.push((t("home_systems.hours_left"), tf("home_systems.hours", &[("n", &format!("{:.1}", p.hours_left))])));
    }
    // The colony's meter (whether the home is tied to its plant, what it has drawn and given back in
    // all) is the Colony page's since 2026-12-20 (pages/colony.rs): this widget is the home's own
    // power, in which the colony's feed is one band of the flow and two lines of the graph.
    if !r.is_empty() {
        ui.add_space(theme.spacing_sm);
        let battery = Vec2::new(theme.touch_target * 2.6, theme.touch_target * 1.2);
        beside(
            ui,
            theme,
            if pct.is_some() { battery.x } else { 0.0 },
            |ui| {
                if let Some(pct) = pct {
                    let s = if pct > BATTERY_LOW_PCT { Standing::Good } else { Standing::Act };
                    level::show(ui, theme, Shape::Battery, battery, pct, 100.0, colour(theme, s));
                }
            },
            |ui| rows(ui, theme, "power", &r),
        );
    }
    let span = graph_heading(ui, theme, layout, "power");
    // The four that are told apart best of the eight, by color-blind eyes too (gui/theme/eyes.rs).
    let [making, using, drawn, returned] = chart_order(theme, [2, 3, 6, 7]);
    let mut lines = vec![ln(t("your_home.line_making"), making, |s| s.making_w), ln(t("your_home.line_using"), using, |s| s.using_w)];
    if p.ship.is_some() {
        lines.push(ln(t("your_home.line_drawn"), drawn, |s| s.drawn_w));
        lines.push(ln(t("your_home.line_returned"), returned, |s| s.returned_w));
    }
    graph(ui, theme, state, span, theme.touch_target * 3.0, true, &watts, &lines);
    ui.add_space(theme.spacing_xs);
    for g in &p.generators {
        let mut words = vec![tf("your_home.running_of", &[("running", &g.running), ("n", &g.count)]), tf("home_systems.watts", &[("n", &format!("{:.0}", g.watts))])];
        if g.fuelled {
            words.push(tn("your_home.fuel_units", i64::from(g.fuel_units), &[]));
        }
        super::line(ui, theme, &tf("common.label_value", &[("label", &machine_name(state, &g.machine)), ("value", &words.join(t("common.clause_separator")))]), theme.text_secondary());
    }
    for b in &p.batteries {
        let pct = if b.capacity_wh > 0.0 { b.charge_wh / b.capacity_wh * 100.0 } else { 0.0 };
        let words = fill(t_marked("home_systems.kwh_of"), &[("n", &kwh(b.charge_wh)), ("cap", &kwh(b.capacity_wh)), ("pct", &format!("{pct:.0}"))]);
        widgets::glossary_words(ui, theme, &tf("common.label_value", &[("label", &counted(state, &b.machine, b.count)), ("value", &words)]), theme.font_size_body, theme.text_secondary());
    }
    if p.generators.iter().any(|g| g.fuelled) {
        super::hands(ui, theme, "your_home.hands_fuel");
    }
}

/// The ship's power and the home's in one chart: each kind of generator, the ship's feed and the
/// battery (while it gives) on the left; the home's loads, the battery (while it takes) and what
/// goes back to the ship on the right, each band as wide as its watts.
fn power_flow(ui: &mut Ui, theme: &Theme, state: &GuiState, view: &HomeView) {
    let (sources, sinks) = power_ends(theme, state, view);
    flow::show(ui, theme, &sources, t("your_home.flow_middle"), &sinks);
}

/// The balance figure's colour. The balance is what the home makes less what it uses. Below
/// nothing, the ship covering the rest is no warning: it is how a ship-fed home runs (since
/// 2026-12-19 the feed is its one supply, so a home with no generator of its own reads "Making
/// 0 W"). So the figure is in the colour of a note, and
/// amber only when no ship covers it (the card's standing says the same, your_home.rs
/// `power_state`).
pub(super) fn balance_ink(theme: &Theme, p: &Power) -> Color32 {
    if p.balance_w >= 0.0 {
        theme.success()
    } else if p.ship.is_some() {
        theme.info()
    } else {
        theme.warning()
    }
}

/// Below this many watts the chart's battery band is the four figures' rounding, not power: each of
/// made, drawn, used and given back is rounded to the watt (home_view's `power`), so what they
/// leave can be off by up to 2 W with nothing flowing.
pub(super) const ROUNDING_W: f32 = 2.5;

/// The power chart's two sides (pure, for the tests). The battery's share is what the rest leaves:
/// made and drawn, less used and given back. That is exact because systems/electrical.rs counts the
/// loads' use without the batteries' charging and meters the charging as drawn (on a fed island the
/// ship's line tops the batteries up, 2026-12-19, "the ship's power is counted once"), so drawn
/// less used is what the batteries take, and each watt is on each side once. On a fed home a
/// remainder is always the batteries charging: what they cannot take goes back to the ship, never
/// to waste, and a store a hair from full is still filling. Off the ship, a remainder with the
/// batteries full is made and not used.
pub(super) fn power_ends(theme: &Theme, state: &GuiState, view: &HomeView) -> (Vec<End>, Vec<End>) {
    let p = &view.power;
    let w = |n: f32| tf("home_systems.watts", &[("n", &format!("{n:.0}"))]);
    // The colours of the graph under it: what is made, what the home uses, and the ship's.
    let [made, home, ship, battery] = chart_order(theme, [2, 3, 6, 0]);
    let palette = chart_order(theme, [2, 7, 1, 4]);
    let mut sources: Vec<End> = p.generators.iter().filter(|g| g.watts > 0.0).enumerate().map(|(i, g)| End::new(counted(state, &g.machine, g.count), g.watts, w(g.watts), palette[i % palette.len()])).collect();
    let listed: f32 = sources.iter().map(|e| e.value).sum();
    // A view whose machines were not folded (a phone's) still has its total.
    if listed < 0.5 && p.making_w > 0.0 {
        sources.push(End::new(t("your_home.made_here"), p.making_w, w(p.making_w), made));
    }
    let (drawn, returned) = p.ship.as_ref().map_or((0.0, 0.0), |s| (s.drawn_w, s.returned_w));
    if drawn > 0.0 {
        sources.push(End::new(t("your_home.from_ship"), drawn, w(drawn), ship));
    }
    let net = p.making_w + drawn - p.using_w - returned;
    let mut sinks = vec![End::new(t("your_home.used_here"), p.using_w, w(p.using_w), home)];
    let room = p.battery_capacity_wh > 0.0 && (p.ship.is_some() || p.battery_wh < p.battery_capacity_wh * 0.999);
    if net > ROUNDING_W && room {
        sinks.push(End::new(t("your_home.into_battery"), net, w(net), battery));
    } else if net > ROUNDING_W {
        sinks.push(End::new(t("your_home.spare_power"), net, w(net), theme.text_muted()));
    } else if net < -ROUNDING_W && p.battery_wh > 0.0 {
        sources.push(End::new(t("your_home.from_battery"), -net, w(-net), battery));
    }
    if returned > 0.0 {
        sinks.push(End::new(t("your_home.to_ship"), returned, w(returned), ship));
    }
    (sources, sinks)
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
pub(super) fn air(ui: &mut Ui, theme: &Theme, state: &GuiState, view: &HomeView, layout: &Layout) {
    let a = &view.air;
    if a.known {
        let b = &layout.air;
        reading(ui, theme, t("home_systems.oxygen"), a.o2_pct, tf("home_systems.percent", &[("n", &format!("{:.1}", a.o2_pct))]), &b.oxygen);
        reading(ui, theme, t("home_systems.co2"), a.co2_pct, tf("home_systems.percent", &[("n", &format!("{:.2}", a.co2_pct))]), &b.co2);
        reading(ui, theme, t("home_systems.pressure"), a.pressure_atm, fill(t_marked("home_systems.atm"), &[("n", &format!("{:.2}", a.pressure_atm))]), &b.pressure);
        reading(ui, theme, t("home_systems.temperature"), a.temp_c, tf("home_systems.celsius", &[("n", &format!("{:.1}", a.temp_c))]), &b.temperature);
        let span = graph_heading(ui, theme, layout, "air");
        let pct1 = |n: f32| tf("home_systems.percent", &[("n", &format!("{n:.1}"))]);
        let pct2 = |n: f32| tf("home_systems.percent", &[("n", &format!("{n:.2}"))]);
        graph(ui, theme, state, span, theme.touch_target * 1.5, false, &pct1, &[ln(t("home_systems.oxygen"), theme.chart_colors()[0], |s| s.o2_pct)]);
        graph(ui, theme, state, span, theme.touch_target * 1.5, true, &pct2, &[ln(t("home_systems.co2"), theme.chart_colors()[3], |s| s.co2_pct)]);
    } else {
        super::line(ui, theme, t("your_home.air_ship_detail"), theme.text_secondary());
    }
    if a.rooms.is_empty() {
        return;
    }
    ui.add_space(theme.spacing_sm);
    let columns = [
        data_table::Column::new(t("your_home.room"), 2.0, 110.0),
        data_table::Column::new(t("home_systems.temperature"), 1.0, 70.0),
        data_table::Column::new(t("your_home.humidity"), 1.0, 70.0),
        data_table::Column::new(t("home_systems.co2"), 1.0, 70.0),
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
            1 => tf("home_systems.celsius", &[("n", &format!("{:.1}", r.temp_c))]),
            2 => tf("home_systems.percent", &[("n", &format!("{:.0}", r.rh_pct))]),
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
