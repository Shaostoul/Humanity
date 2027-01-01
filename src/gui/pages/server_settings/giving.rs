//! Server settings > Goal and wishlist (2027-01-01, docs/design/funding.md): where the server's owner
//! changes what the Donate page says giving goes to. Each wish, step and line has its own small form, and
//! Save sends that one alone through the action registry (`giving.*`, src/relay/admin/giving.rs), so two of
//! the owner's devices never write over each other's lists. What the server answers with is shown at once.
//!
//! A step's amount has no box: it is worked out from the lines, and the page shows it here as people see it.
//! On the website the same five actions stand under "Every admin action".

use std::collections::BTreeMap;

use egui::RichText;
use serde_json::{json, Value};

use humanity_core::i18n::{t, tf};
use humanity_protocol::calendar::date_string;
use humanity_protocol::giving::{amounts, Kind, Line, Step, Wish, NAME_MAX, TEXT_MAX};
use humanity_protocol::server_books::{Every, LINK_MAX};

use super::admin_api;
use crate::gui::pages::giving::{amount_words, line_words};
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, ask_first, icons, view_toggle, Hint as _, TouchField as _};
use crate::gui::GuiState;

/// A box of a form: the input it fills, and how it is asked for. Its words are `giving_admin.<name>` and its
/// hint `giving_admin.<name>_hint`.
enum Ask {
    /// Words, at most so many characters.
    Words(usize),
    /// An amount, a day or a month: short.
    Short(&'static str),
    /// One of a few, each word a key of giving_admin.
    One(&'static [(&'static str, &'static str, &'static str)]),
    Picture,
}

type Field = (&'static str, &'static str, &'static str, Ask);

const WISH: &[Field] = &[
    ("name", "giving_admin.wish_name", "giving_admin.wish_name_hint", Ask::Words(NAME_MAX)),
    ("why", "giving_admin.why", "giving_admin.why_hint", Ask::Words(TEXT_MAX)),
    ("kind", "giving_admin.kind", "giving_admin.kind_hint", Ask::One(&[("need", "donate_goal.need", "giving_admin.need_hint"), ("want", "donate_goal.want", "giving_admin.want_hint")])),
    ("icon", "giving_admin.icon", "giving_admin.icon_hint", Ask::Picture),
    ("usd", "giving_admin.price", "giving_admin.price_hint", Ask::Short("giving_admin.usd_example")),
    ("usd_read", "giving_admin.price_read", "giving_admin.price_read_hint", Ask::Short("giving_admin.day_example")),
    ("link", "giving_admin.link", "giving_admin.link_hint", Ask::Words(LINK_MAX)),
    ("got", "giving_admin.got", "giving_admin.got_hint", Ask::Short("giving_admin.day_example")),
    ("thanks", "giving_admin.thanks", "giving_admin.thanks_hint", Ask::Words(TEXT_MAX)),
];

const STEP: &[Field] = &[
    ("name", "giving_admin.step_name", "giving_admin.step_name_hint", Ask::Words(NAME_MAX)),
    ("brings", "giving_admin.brings", "giving_admin.brings_hint", Ask::Words(TEXT_MAX)),
    ("icon", "giving_admin.icon", "giving_admin.icon_hint", Ask::Picture),
    ("note", "giving_admin.note", "giving_admin.note_hint", Ask::Words(TEXT_MAX)),
    ("cite", "giving_admin.cite", "giving_admin.cite_hint", Ask::Words(TEXT_MAX)),
    ("link", "giving_admin.source_link", "giving_admin.source_link_hint", Ask::Words(LINK_MAX)),
];

const LINE: &[Field] = &[
    ("what", "giving_admin.what", "giving_admin.what_hint", Ask::Words(NAME_MAX)),
    ("usd", "giving_admin.usd", "giving_admin.usd_hint", Ask::Short("giving_admin.usd_example")),
    ("every", "giving_admin.every", "giving_admin.every_hint", Ask::One(&[("month", "giving_admin.month", "giving_admin.month_hint"), ("year", "giving_admin.year", "giving_admin.year_hint")])),
    ("as_of", "giving_admin.as_of", "giving_admin.as_of_hint", Ask::Short("giving_admin.month_example")),
    ("later_usd", "giving_admin.later_usd", "giving_admin.later_usd_hint", Ask::Short("giving_admin.usd_example")),
    ("later_from", "giving_admin.later_from", "giving_admin.later_from_hint", Ask::Short("giving_admin.day_example")),
];

/// An open form: what it will run, its heading and its boxes, by the names of the action's inputs.
#[derive(Debug, Clone, PartialEq)]
struct Form {
    action: &'static str,
    title: &'static str,
    values: BTreeMap<&'static str, String>,
}

/// On `state.servers.admin_console.giving`.
#[derive(Debug, Default)]
pub struct Editor {
    form: Option<Form>,
    /// The press that asks before it takes something out.
    asking: Option<String>,
    /// The action that was sent and has not been answered.
    sent: Option<&'static str>,
    /// How the last one went.
    said: Option<(bool, String)>,
}

fn values<const N: usize>(pairs: [(&'static str, &str); N]) -> BTreeMap<&'static str, String> {
    pairs.into_iter().filter(|(_, v)| !v.is_empty()).map(|(k, v)| (k, v.to_string())).collect()
}

fn wish_values(w: &Wish) -> BTreeMap<&'static str, String> {
    let kind = if w.kind == Kind::Want { "want" } else { "need" };
    values([("id", &w.id), ("name", &w.name), ("why", &w.why), ("kind", kind), ("icon", &w.icon), ("usd", &w.usd), ("usd_read", &w.usd_read), ("link", &w.link), ("got", &w.got), ("thanks", &w.thanks)])
}

fn step_values(s: &Step) -> BTreeMap<&'static str, String> {
    values([("id", &s.id), ("name", &s.name), ("brings", &s.brings), ("icon", &s.icon), ("note", &s.note), ("cite", &s.cite), ("link", &s.link)])
}

fn line_values(step: &str, l: &Line) -> BTreeMap<&'static str, String> {
    let every = if l.every == Every::Year { "year" } else { "month" };
    values([("step", step), ("id", &l.id), ("what", &l.what), ("usd", &l.usd), ("every", every), ("as_of", &l.as_of), ("later_usd", &l.later_usd), ("later_from", &l.later_from)])
}

/// What the action is sent: every box that holds something. A price typed today was read today unless its
/// box says another day, and without a price there is no day.
fn inputs(form: &Form, today: i64) -> Value {
    let mut out = serde_json::Map::new();
    for (k, v) in &form.values {
        if !v.trim().is_empty() {
            out.insert(k.to_string(), v.trim().into());
        }
    }
    if form.action == "giving.wish" {
        if out.contains_key("usd") {
            out.entry("usd_read").or_insert_with(|| date_string(today).into());
        } else {
            out.remove("usd_read");
        }
    }
    Value::Object(out)
}

fn send(state: &mut GuiState, action: &'static str, inputs: Value) {
    state.servers.admin_console.results.remove(action);
    let ed = &mut state.servers.admin_console.giving;
    ed.sent = Some(action);
    ed.said = None;
    admin_api::run_action(state, action, inputs, None);
}

/// Take in the answer to what was sent: the lists as the server has them now, or why it said no (the form
/// then stays as it was typed).
fn answered(state: &mut GuiState) {
    let Some(action) = state.servers.admin_console.giving.sent else { return };
    let Some((ok, words)) = state.servers.admin_console.results.get(action).cloned() else { return };
    if ok {
        if let Some(data) = state.servers.admin_console.answers.get(action).cloned() {
            state.governance.giving.take(&data);
        }
    }
    let ed = &mut state.servers.admin_console.giving;
    ed.sent = None;
    ed.said = Some(if ok {
        ed.form = None;
        (true, t("giving_admin.saved").to_string())
    } else {
        (false, tf("giving_admin.refused", &[("why", &words)]))
    });
}

fn words(ui: &mut egui::Ui, text: &str, size: f32, color: egui::Color32) {
    ui.add(egui::Label::new(RichText::new(text).size(size).color(color)).wrap());
}

/// Draw the part. `role`: this person's here.
pub(crate) fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, role: &str) {
    crate::gui::giving::poll(state, ui.ctx());
    answered(state);
    let small = theme.font_size_small;
    words(ui, t("giving_admin.intro"), theme.font_size_body, theme.text_secondary());
    if !crate::net::roles::is_owner_role(role) {
        words(ui, t("giving_admin.owner_only"), small, theme.text_muted());
        return;
    }
    let today = crate::gui::server_books::today();
    let (wishes, steps) = (crate::gui::giving::wishes(state), crate::gui::giving::steps(state));
    // Taken out for the frame, so the drawing below can read the rest of the state.
    let mut ed = std::mem::take(&mut state.servers.admin_console.giving);
    let mut press: Option<(&'static str, Value)> = None;
    if let Some((ok, said)) = &ed.said {
        words(ui, said, small, if *ok { theme.success() } else { theme.warning() });
    }
    if ed.sent.is_some() {
        words(ui, t("giving_admin.saving"), small, theme.text_muted());
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(250));
    }
    ui.add_space(theme.spacing_sm);

    widgets::subsection_label(ui, theme, t("donate_goal.wishes_title"));
    let icons_offered = state.governance.donate_giving.icons.clone();
    for (i, w) in wishes.iter().enumerate() {
        let kind = if w.kind == Kind::Want { t("donate_goal.want") } else { t("donate_goal.need") };
        let under = if w.why.is_empty() { kind.to_string() } else { format!("{kind}: {}", w.why) };
        row(ui, theme, &mut ed, &mut press, Row { list: "wish", id: &w.id, step: None, name: &w.name, under: &under, icon: &w.icon, up: (i > 0).then_some(i), values: wish_values(w) });
        form_under(ui, theme, &mut ed, &mut press, &icons_offered, ("giving.wish", &w.id, None), Some(("wish", w.name.as_str())), today);
    }
    if widgets::Button::primary(t("giving_admin.add_wish")).hint("giving_admin.add_wish_hint").show(ui, theme) {
        ed.form = Some(Form { action: "giving.wish", title: "giving_admin.add_wish", values: values([("kind", "need")]) });
    }
    form_under(ui, theme, &mut ed, &mut press, &icons_offered, ("giving.wish", "", None), None, today);
    as_shipped(ui, theme, &mut ed, &mut press, "wishes", state.governance.giving.changed.wishes.is_some());
    ui.add_space(theme.spacing_lg);

    widgets::subsection_label(ui, theme, t("donate_goal.steps_title"));
    words(ui, t("giving_admin.steps_line"), theme.font_size_body, theme.text_secondary());
    ui.add_space(theme.spacing_xs);
    for (i, (s, sum)) in steps.iter().zip(amounts(&steps, today)).enumerate() {
        let under = if sum.total > 0 { amount_words(&sum).0 } else { String::new() };
        row(ui, theme, &mut ed, &mut press, Row { list: "step", id: &s.id, step: None, name: &s.name, under: &under, icon: &s.icon, up: (i > 0).then_some(i), values: step_values(s) });
        form_under(ui, theme, &mut ed, &mut press, &icons_offered, ("giving.step", &s.id, None), Some(("step", s.name.as_str())), today);
        ui.indent(("giving_lines", &s.id), |ui| {
            for l in &s.lines {
                let (now, from) = line_words(l, false, today);
                let under = format!("{now}. {from}");
                row(ui, theme, &mut ed, &mut press, Row { list: "line", id: &l.id, step: Some(&s.id), name: &l.what, under: &under, icon: "", up: None, values: line_values(&s.id, l) });
                form_under(ui, theme, &mut ed, &mut press, &icons_offered, ("giving.line", &l.id, Some(&s.id)), Some(("line", l.what.as_str())), today);
            }
            if widgets::Button::secondary(t("giving_admin.add_line")).hint("giving_admin.add_line_hint").show(ui, theme) {
                let month = humanity_core::text::prefix(&date_string(today), 7).to_string();
                ed.form = Some(Form { action: "giving.line", title: "giving_admin.add_line", values: values([("step", &s.id), ("every", "month"), ("as_of", &month)]) });
            }
            form_under(ui, theme, &mut ed, &mut press, &icons_offered, ("giving.line", "", Some(&s.id)), None, today);
        });
        ui.add_space(theme.spacing_sm);
    }
    if widgets::Button::secondary(t("giving_admin.add_step")).hint("giving_admin.add_step_hint").show(ui, theme) {
        ed.form = Some(Form { action: "giving.step", title: "giving_admin.add_step", values: BTreeMap::new() });
    }
    form_under(ui, theme, &mut ed, &mut press, &icons_offered, ("giving.step", "", None), None, today);
    as_shipped(ui, theme, &mut ed, &mut press, "steps", state.governance.giving.changed.steps.is_some());

    state.servers.admin_console.giving = ed;
    if let Some((action, inputs)) = press {
        send(state, action, inputs);
    }
}

/// One thing on a list.
struct Row<'a> {
    /// `wish`, `step` or `line`, as `giving.remove` names it.
    list: &'static str,
    id: &'a str,
    /// The step a line is in.
    step: Option<&'a str>,
    name: &'a str,
    under: &'a str,
    icon: &'a str,
    /// Where it goes when moved up (1 is the first), when it can.
    up: Option<usize>,
    values: BTreeMap<&'static str, String>,
}

/// Its picture, name and what it says, with Change and Move up at the right. Taking it out is in its form: a red
/// button on every row made the page a wall of them (seen in its first picture, 2027-01-01).
fn row(ui: &mut egui::Ui, theme: &Theme, ed: &mut Editor, press: &mut Option<(&'static str, Value)>, r: Row) {
    let (change, title) = match r.list {
        "wish" => ("giving.wish", "giving_admin.change_wish"),
        "step" => ("giving.step", "giving_admin.change_step"),
        _ => ("giving.line", "giving_admin.change_line"),
    };
    ui.push_id(("giving_row", r.list, r.step, r.id), |ui| {
        // The buttons first, from the right, so the words have all that is left, whatever a language's buttons take.
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
            if widgets::Button::secondary(t("giving_admin.change")).hint("giving_admin.change_hint").show(ui, theme) {
                ed.form = Some(Form { action: change, title, values: r.values.clone() });
                ed.said = None;
            }
            if let Some(place) = r.up {
                if widgets::Button::ghost(t("giving_admin.up")).hint("giving_admin.up_hint").show(ui, theme) {
                    let mut inputs: serde_json::Map<String, Value> = r.values.iter().map(|(k, v)| (k.to_string(), v.as_str().into())).collect();
                    inputs.insert("place".into(), place.into());
                    *press = Some((change, Value::Object(inputs)));
                }
            }
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Min), |ui| {
                if let Some(picture) = icons::named(r.icon) {
                    let (rect, _) = ui.allocate_exact_size(egui::Vec2::splat(theme.font_size_heading), egui::Sense::hover());
                    picture.paint(ui.painter(), rect, theme.accent());
                }
                ui.vertical(|ui| {
                    words(ui, r.name, theme.font_size_body, theme.text_primary());
                    if !r.under.is_empty() {
                        words(ui, r.under, theme.font_size_small, theme.text_secondary());
                    }
                });
            });
        });
    });
    ui.add_space(theme.spacing_sm);
}

/// "Use the list HumanityOS ships with", once the owner has changed it.
fn as_shipped(ui: &mut egui::Ui, theme: &Theme, ed: &mut Editor, press: &mut Option<(&'static str, Value)>, list: &'static str, changed: bool) {
    if !changed {
        return;
    }
    let ask = ask_first::Ask {
        id: list,
        button: t("giving_admin.as_shipped"),
        hint: "giving_admin.as_shipped_hint",
        lost: t("giving_admin.as_shipped_lost"),
        yes: t("giving_admin.as_shipped_yes"),
    };
    if ask_first::show(ui, theme, &mut ed.asking, ask) {
        *press = Some(("giving.as_shipped", json!({ "list": list })));
    }
}

/// The open form, drawn under what it changes: `of` is its action, the row's id ("" for a new one) and, for
/// a line, its step. `old`: the list and name of what is there already, which can be taken out.
#[allow(clippy::too_many_arguments)]
fn form_under(ui: &mut egui::Ui, theme: &Theme, ed: &mut Editor, press: &mut Option<(&'static str, Value)>, icons_offered: &[String], of: (&str, &str, Option<&str>), old: Option<(&str, &str)>, today: i64) {
    let holds = |f: &Form, k: &str| f.values.get(k).cloned().unwrap_or_default();
    if !ed.form.as_ref().is_some_and(|f| f.action == of.0 && holds(f, "id") == of.1 && of.2.is_none_or(|s| holds(f, "step") == s)) {
        return;
    }
    let Some(mut form) = ed.form.take() else { return };
    let fields = match form.action {
        "giving.wish" => WISH,
        "giving.step" => STEP,
        _ => LINE,
    };
    let mut close = false;
    widgets::card(ui, theme, |ui| {
        ui.set_width(ui.available_width());
        widgets::subsection_label(ui, theme, t(form.title));
        for &(name, label, hint, ref ask) in fields {
            // A day a price was read, and a thank-you, are asked only once there is a price and a day it came.
            let first = match name {
                "usd_read" => "usd",
                "thanks" => "got",
                "later_from" => "later_usd",
                _ => "",
            };
            if !first.is_empty() && holds(&form, first).trim().is_empty() {
                continue;
            }
            words(ui, t(label), theme.font_size_small, theme.text_secondary());
            let value = form.values.entry(name).or_default();
            match ask {
                Ask::Words(max) => text_box(ui, value, *max, "", label, hint),
                Ask::Short(example) => text_box(ui, value, 12, t(example), label, hint),
                Ask::One(choices) => {
                    let shown: Vec<_> = choices.iter().map(|&(_, word, hint)| view_toggle::Choice { word: t(word), hint, picture: view_toggle::Picture::None }).collect();
                    let mut chosen = choices.iter().position(|(id, ..)| id == value).unwrap_or(0);
                    view_toggle::show_choices(ui, theme, ("giving_form", name), &shown, &mut chosen);
                    *value = choices[chosen].0.to_string();
                }
                Ask::Picture => {
                    ui.horizontal_wrapped(|ui| {
                        for icon in icons_offered {
                            let Some(picture) = icons::named(icon) else { continue };
                            let side = theme.font_size_title * 1.4;
                            let (rect, r) = ui.allocate_exact_size(egui::Vec2::splat(side).max(widgets::touch::min(ui)), egui::Sense::click());
                            let on = value == icon;
                            if on || r.hovered() {
                                ui.painter().rect_filled(rect, theme.border_radius, if on { theme.bg_tertiary() } else { theme.bg_secondary() });
                            }
                            picture.paint(ui.painter(), rect.shrink(side * 0.15), if on { theme.accent() } else { theme.text_secondary() });
                            if r.called(icon).hint(hint).clicked() {
                                *value = if on { String::new() } else { icon.clone() };
                            }
                        }
                    });
                }
            }
            ui.add_space(theme.spacing_xs);
        }
        ui.horizontal_wrapped(|ui| {
            if widgets::Button::primary(t("giving_admin.save")).disabled(ed.sent.is_some()).hint("giving_admin.save_hint").show(ui, theme) {
                *press = Some((form.action, inputs(&form, today)));
            }
            if widgets::Button::secondary(t("giving_admin.close")).hint("giving_admin.close_hint").show(ui, theme) {
                close = true;
            }
        });
        if let Some((list, name)) = old {
            ui.add_space(theme.spacing_sm);
            let ask = ask_first::Ask {
                id: &[list, of.2.unwrap_or_default(), of.1].join(":"),
                button: t("giving_admin.take_out"),
                hint: "giving_admin.take_out_hint",
                lost: &tf("giving_admin.take_out_lost", &[("name", &name)]),
                yes: t("giving_admin.take_out_yes"),
            };
            if ask_first::show(ui, theme, &mut ed.asking, ask) {
                let mut inputs = json!({ "list": list, "id": of.1 });
                if let Some(step) = of.2 {
                    inputs["step"] = step.into();
                }
                *press = Some(("giving.remove", inputs));
            }
        }
    });
    ui.add_space(theme.spacing_sm);
    if !close {
        ed.form = Some(form);
    }
}

fn text_box(ui: &mut egui::Ui, value: &mut String, max: usize, example: &str, label: &'static str, hint: &'static str) {
    let r = ui.add(egui::TextEdit::singleline(value).touch(ui).desired_width(f32::INFINITY).char_limit(max).hint_text(example)).called(t(label)).hint(hint);
    crate::gui::visible_area::keep_in_view(ui, &r);
}

#[cfg(test)]
#[path = "giving_tests.rs"]
pub(crate) mod tests;
