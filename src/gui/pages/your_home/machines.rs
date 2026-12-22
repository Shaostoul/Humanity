//! Your home's machines and drone widgets (the dashboard, rung D10, 2026-12-18;
//! docs/design/companion-play.md, "The dashboard").
//!
//! - MACHINES: each fold of like automated machines as a row with a dot in its state's colour, its
//!   name and count, what it is doing in words, and what it makes and keeps, set with the walk-up
//!   card's own controls (gui/home_acts.rs) and sent through the one judge with the view's version
//!   (companion play rung 2); then every switch and thermostat, folded by type.
//! - DRONE: its trip as four steps (docked, flying out, mining, flying home) with the one it is on
//!   lit, its battery as a battery, where it is and when it is back in words, Keep mining and its
//!   Stop, and the trips before its next service.

use egui::{RichText, Ui, Vec2};

use humanity_core::i18n::{t, tf, tn};
use humanity_systems::home_actions::{Act, Machines, SwitchFold};
use humanity_systems::home_view::{DronePhaseView, HomeView};

use super::{auto_words, colour, counted, when};
use crate::gui::home_acts;
use crate::gui::theme::Theme;
use crate::gui::widgets::level::{self, Shape};
use crate::gui::widgets::{self, data_table};
use crate::gui::GuiState;

/// The machines widget's body.
pub(super) fn machines(ui: &mut Ui, theme: &Theme, state: &GuiState, view: &HomeView, sends: &mut Vec<Act>) {
    for (i, m) in view.machines.iter().enumerate() {
        if i > 0 {
            ui.separator();
        }
        let (s, words) = auto_words(m);
        ui.horizontal(|ui| {
            data_table::dot(ui, theme, colour(theme, s));
            ui.add(egui::Label::new(RichText::new(counted(state, &m.machine, m.ids.len() as u32)).size(theme.font_size_body).strong().color(theme.text_primary())).wrap());
        });
        super::line(ui, theme, &words, colour(theme, s));
        if !m.doing.is_empty() {
            super::line(ui, theme, &tf("your_home.machine_on", &[("recipe", &m.doing)]), theme.text_secondary());
        }
        // What it makes and keeps, set as the walk-up card sets it, for every machine of the fold.
        let salt = m.ids.join(",");
        let options = home_acts::station_options(state, &m.machine);
        let fold = || Machines::Ids(m.ids.clone());
        if options.is_empty() {
            super::line(ui, theme, &tf("your_home.machine_makes", &[("recipe", &m.recipe_name)]), theme.text_secondary());
        } else if let Some(recipe) = home_acts::recipe_control(ui, theme, &salt, &m.recipe, &options) {
            sends.push(Act::Makes { machines: fold(), recipe, keep: m.keep });
        }
        let item = home_acts::made_by(state, &m.recipe);
        if !item.is_empty() {
            if let Some(keep) = home_acts::keep_control(ui, theme, &salt, &item, m.keep) {
                sends.push(Act::Makes { machines: fold(), recipe: m.recipe.clone(), keep });
            }
        }
        // Its list, as it stands this step where the world is here (the view is up to a second old).
        let live = state.homes.makers.iter().find(|n| n.ids.iter().any(|i| m.ids.contains(i)) && !n.list.is_empty());
        let (id, list) = live.map_or((m.ids.first(), &m.list), |n| (n.ids.first(), &n.list));
        if let Some(act) = id.and_then(|id| home_acts::list_control(ui, theme, id, list)) {
            sends.push(act);
        }
    }
    if !view.switches.is_empty() {
        if !view.machines.is_empty() {
            ui.separator();
        }
        ui.add(egui::Label::new(RichText::new(t("your_home.switches")).size(theme.font_size_body).strong().color(theme.text_primary())).wrap());
        for f in &view.switches {
            switch_row(ui, theme, state, f, sends);
        }
    }
}

/// A row of switches: one machine type, its switch for all of them (`Machines::Every`) and its
/// thermostat, drawn as the walk-up card draws one machine's.
fn switch_row(ui: &mut Ui, theme: &Theme, state: &GuiState, f: &SwitchFold, sends: &mut Vec<Act>) {
    super::line(ui, theme, &counted(state, &f.machine, f.count), theme.text_secondary());
    let every = || Machines::Every(f.machine.clone());
    if let Some(on) = f.on {
        if let Some(target) = home_acts::power_control(ui, theme, on, f.count) {
            sends.push(Act::Power { machines: every(), on: target });
        }
    }
    if let Some((set, lo, hi)) = f.setpoint {
        if let Some(celsius) = home_acts::setpoint_control(ui, theme, &f.machine, set, lo, hi) {
            sends.push(Act::Setpoint { machines: every(), celsius });
        }
    }
}

/// A drone phase's place among the trip's four steps.
fn step_of(phase: &DronePhaseView) -> usize {
    match phase {
        DronePhaseView::Docked => 0,
        DronePhaseView::Outbound => 1,
        DronePhaseView::Mining => 2,
        DronePhaseView::Returning => 3,
    }
}

/// A drone phase in one or two words, for the trip's steps and the status band.
pub(super) fn phase_word(phase: &DronePhaseView) -> &'static str {
    match phase {
        DronePhaseView::Docked => t("your_home.drone_step_docked"),
        DronePhaseView::Outbound => t("your_home.drone_step_out"),
        DronePhaseView::Mining => t("your_home.drone_step_mining"),
        DronePhaseView::Returning => t("your_home.drone_step_home"),
    }
}

/// The drone widget's body.
pub(super) fn drone(ui: &mut Ui, theme: &Theme, view: &HomeView, sends: &mut Vec<Act>) {
    let Some(d) = &view.drone else { return };
    // The trip's four steps, the one it is on lit.
    let at = step_of(&d.phase);
    let steps = [DronePhaseView::Docked, DronePhaseView::Outbound, DronePhaseView::Mining, DronePhaseView::Returning];
    ui.horizontal_wrapped(|ui| {
        for (i, p) in steps.iter().enumerate() {
            if i > 0 {
                let (r, _) = ui.allocate_exact_size(Vec2::new(theme.spacing_md, theme.font_size_body), egui::Sense::hover());
                ui.painter().line_segment([r.left_center(), r.right_center()], egui::Stroke::new(2.0, if i <= at { theme.accent() } else { theme.border() }));
            }
            let lit = i == at;
            let words = RichText::new(phase_word(p)).size(theme.font_size_body).color(if lit { theme.text_strong() } else { theme.text_muted() });
            let words = if lit { words.strong() } else { words };
            egui::Frame::NONE
                .fill(if lit { theme.accent().gamma_multiply(0.25) } else { egui::Color32::TRANSPARENT })
                .stroke(egui::Stroke::new(1.0, if lit { theme.accent() } else { theme.border() }))
                .corner_radius(egui::CornerRadius::same(theme.border_radius as u8))
                .inner_margin(egui::Margin::symmetric(theme.spacing_sm as i8, theme.spacing_xs as i8))
                .show(ui, |ui| {
                    ui.add(egui::Label::new(words).selectable(false));
                });
        }
    });
    ui.add_space(theme.spacing_xs);
    let back = d.back_at.map(|at| when(at, view)).unwrap_or_default();
    let kg = |grams: u32| humanity_core::amount::mass_words(f64::from(grams));
    let place = match d.phase {
        DronePhaseView::Docked => tf("your_home.drone_docked", &[("pct", &format!("{:.0}", d.pack_pct))]),
        DronePhaseView::Outbound => tf("your_home.drone_outbound", &[("target", &d.target), ("when", &back)]),
        DronePhaseView::Mining => tf("your_home.drone_mining", &[("target", &d.target), ("when", &back)]),
        DronePhaseView::Returning => tf("your_home.drone_returning", &[("cargo", &kg(d.cargo)), ("cap", &kg(d.capacity)), ("when", &back)]),
    };
    ui.horizontal(|ui| {
        level::show(ui, theme, Shape::Battery, Vec2::new(theme.touch_target * 1.4, theme.touch_target * 0.6), d.pack_pct, 100.0, theme.success());
        ui.label(RichText::new(tf("your_home.battery_pct", &[("pct", &format!("{:.0}", d.pack_pct))])).size(theme.font_size_body).color(theme.text_secondary()));
    });
    super::line(ui, theme, &place, theme.text_primary());
    if let Some(target) = &d.keep_mining {
        ui.horizontal_wrapped(|ui| {
            super::line(ui, theme, &tf("your_home.drone_keep", &[("target", target)]), theme.text_secondary());
            // Keep mining off, through the one judge as the Mining panel's Stop. A new trip is the
            // Mining panel's for now: it needs the asteroids, which the view does not carry.
            if widgets::Button::secondary(t("your_home.keep_mining_stop")).hint("your_home.keep_mining_stop_hint").show(ui, theme) {
                sends.push(Act::KeepMining { target: None });
            }
        });
    }
    if let Some(target) = &d.held_launch {
        super::line(ui, theme, &tf("your_home.drone_held", &[("target", target)]), theme.text_secondary());
    }
    super::line(ui, theme, &tn("your_home.drone_trips", i64::from(d.trips_left), &[]), theme.text_muted());
}

/// How the drone stands, in words: on the status band and its card's heading.
pub(super) fn drone_words(view: &HomeView) -> String {
    view.drone.as_ref().map(|d| match d.phase {
        DronePhaseView::Docked => tf("your_home.drone_docked", &[("pct", &format!("{:.0}", d.pack_pct))]),
        _ => d.back_at.map(|at| tf("your_home.drone_back", &[("when", &when(at, view))])).unwrap_or_else(|| phase_word(&d.phase).to_string()),
    }).unwrap_or_default()
}
