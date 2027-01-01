//! Numbers of the server's that an admin sets, as one form (2026-12-25): each with its name, what is counted
//! behind the box, and a word for what 0 means where 0 is not just a small number ("no limit", "never"). Save
//! runs one action of the server's registry with the numbers that were changed and no others; one press puts
//! back what a Save replaced (widgets/save_row.rs).
//!
//! Until then each panel had boxes with the server's number in grey, and "an empty box keeps the number shown
//! in grey" under them.
//!
//! HOW FAR A NUMBER GOES is the registry's (data/admin/actions.json: `min`, `max`), so the box takes nothing the
//! server would refuse.

use std::collections::BTreeMap;

use egui::RichText;
use humanity_core::i18n::t;
use serde_json::{json, Map, Value};

use super::admin_api::run_action;
use crate::gui::theme::Theme;
use crate::gui::widgets::save_row::{self, Hints, Pressed};
use crate::gui::widgets::{self, Hint as _};
use crate::gui::GuiState;

/// One number of a form.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Number {
    /// Its name among the action's inputs, and in the server's answer.
    pub field: &'static str,
    /// The keys of its name and its hint.
    pub label: &'static str,
    pub hint: &'static str,
    /// The key of what is counted: "minutes".
    pub unit: &'static str,
    /// The key of what stands there instead while it is 0. Empty: 0 is a number like the others.
    pub zero: &'static str,
}

/// What a form holds between two frames.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Form {
    /// What was changed and is not on the server yet.
    typed: BTreeMap<&'static str, i64>,
    /// What the last Save replaced.
    before: Map<String, Value>,
}

/// The least and the most the registry lets `field` of `action` be.
fn bounds(action: &str, field: &str) -> (i64, i64) {
    let input = crate::relay::admin::find(action).and_then(|a| a.inputs.iter().find(|i| i.name == field));
    input.map_or((0, i64::from(u32::MAX)), |i| (i.min.unwrap_or(0), i.max.unwrap_or(i64::from(u32::MAX))))
}

impl Form {
    /// What `field` shows: what was typed, else what the server has.
    fn shown(&self, field: &str, now: &Value) -> i64 {
        self.typed.get(field).copied().unwrap_or_else(|| now[field].as_i64().unwrap_or(0))
    }

    fn type_in(&mut self, field: &'static str, n: i64, now: &Value) {
        if now[field].as_i64().unwrap_or(0) == n {
            self.typed.remove(field);
        } else {
            self.typed.insert(field, n);
        }
    }

    /// What a Save sends: what was changed, and `who` it is about.
    fn save(&mut self, who: &Value, now: &Value) -> Value {
        self.before = self.typed.keys().map(|f| (f.to_string(), now[*f].clone())).collect();
        with(who, self.typed.iter().map(|(f, n)| (f.to_string(), json!(n))))
    }

    /// Whether the last Save changed something that can be put back.
    fn undoes(&self, now: &Value) -> bool {
        self.before.iter().any(|(f, was)| now[f] != *was)
    }
}

/// `who`, with `more`.
fn with(who: &Value, more: impl IntoIterator<Item = (String, Value)>) -> Value {
    let mut all = who.as_object().cloned().unwrap_or_default();
    all.extend(more);
    Value::Object(all)
}

/// One number: its name, its box, which goes from the least to the most, and what is counted or what 0 means.
pub(super) fn row(ui: &mut egui::Ui, theme: &Theme, n: &Number, (least, most): (i64, i64), value: &mut i64) {
    widgets::form_row_wide(ui, theme, t(n.label), |ui| {
        ui.add(egui::DragValue::new(value).range(least..=most).speed(((most - least) as f64 / 2000.0).clamp(0.05, 5.0))).hint(n.hint);
        let unit = if *value == 0 && !n.zero.is_empty() { n.zero } else { n.unit };
        ui.label(RichText::new(t(unit)).size(theme.font_size_body).color(theme.text_secondary()));
    });
}

/// The numbers and their Save, over `action`. `now`: what the server has, by field. `who`: what else the action
/// needs to know, sent with every Save (`{}`: nothing). Two forms over one action are told apart by it and by their
/// first number.
pub(super) fn form(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, action: &'static str, who: Value, now: &Value, numbers: &[Number]) {
    let of = format!("{action}{who}{}", numbers[0].field);
    let mut form = state.servers.admin_console.numbers.remove(&of).unwrap_or_default();
    for n in numbers {
        let mut value = form.shown(n.field, now);
        row(ui, theme, n, bounds(action, n.field), &mut value);
        form.type_in(n.field, value, now);
    }
    // What the server has caught up with is no edit any more.
    form.typed.retain(|f, n| now[*f].as_i64().unwrap_or(0) != *n);
    let hints = Hints { save: "save_row.save_numbers_hint", undo: "save_row.put_back_saved_hint" };
    let changed = !form.typed.is_empty();
    let pressed = ui.horizontal_wrapped(|ui| save_row::show(ui, theme, changed, form.undoes(now), hints)).inner;
    match pressed {
        Some(Pressed::Save) => {
            let inputs = form.save(&who, now);
            run_action(state, action, inputs, None);
        }
        Some(Pressed::PutBack) if changed => form.typed.clear(),
        Some(Pressed::PutBack) => run_action(state, action, with(&who, std::mem::take(&mut form.before)), None),
        None => {}
    }
    state.servers.admin_console.numbers.insert(of, form);
}

/// A switch the server keeps, saved as it is turned: its name, its hint, and what it means on and off, by their
/// keys. True when it was pressed; it shows what the server has, so it turns once the server has it.
pub(super) fn switch(ui: &mut egui::Ui, theme: &Theme, [name, hint, on, off]: [&'static str; 4], now: bool) -> bool {
    let mut value = now;
    let flipped = widgets::with_hint(ui, hint, |ui| widgets::said_switch(ui, theme, t(name), &mut value, t(on), t(off)));
    ui.add_space(theme.spacing_sm);
    flipped
}

/// Whether a number typed on a topic is not on the server yet.
pub(super) fn unsaved(state: &GuiState, action: &str) -> bool {
    state.servers.admin_console.numbers.iter().any(|(of, form)| of.starts_with(action) && !form.typed.is_empty())
}

#[cfg(test)]
#[path = "numbers_tests.rs"]
pub(crate) mod tests;
