//! THE HOME'S ACTIONS ON THE GUI SIDE (companion play rung 2, 2026-11-29;
//! docs/design/companion-play.md sections 3, 4.3 and 4.6): what the walk-up card, the Mining panel and
//! the Your home page set, queued for the one judge (`humanity_systems::home_actions::act`, run by
//! engine/home_acts.rs once a step), the answers it gave each of them, and the controls they share.
//!
//! ONE SET OF CONTROLS (section 3: "The walk-up card and the in-world pages get every control the panel
//! has, from the same contract"). The card standing at a machine and the Your home page draw the SAME
//! functions here ([`recipe_control`], [`keep_control`], [`power_control`], [`setpoint_control`]) and
//! send the same `Act`; only the machines they name differ (the card its one machine, the page a fold of
//! them). A control only the page had would be a second, cheaper path, which the plan forbids.
//!
//! WHAT NUMBERS ARE SENT: a keep target or a setpoint is changed with − and + on a draft beside the
//! value, then sent once with Set, so a press is one action (the judge meters a sender at ten at once,
//! then one a second, section 5). A switch and a recipe go as they are pressed.
//!
//! THE ANSWERS: each surface shows the last refusal it got, in the judge's words by key
//! ([`refusal_words`]), under its controls, until its next press. A done answer shows nothing: the
//! machine changing is the answer.

use egui::{RichText, Ui};
use humanity_core::i18n::{t, tf, tn};
use humanity_systems::home_actions::{max_keep, Act, Answer, Controls, Machines, Reason, MAX_KEEP};
use humanity_systems::home_view::{AutoMachine, Listed};

use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Hint};
use crate::gui::GuiState;

/// Where a press was made, so its answer is shown there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Surface {
    /// The walk-up card, standing at the machine in the world.
    Card,
    /// The Your home page.
    Page,
    /// The Inventory's Mining panel.
    Mining,
    /// The recipe book (pages/crafting.rs).
    Crafting,
}

/// A press waiting for the judge: where it was made, what it sets, and the view version it was made
/// on (None: on the machine itself, which shows it as it is now).
#[derive(Debug, Clone, PartialEq)]
pub struct Pending {
    pub from: Surface,
    pub act: Act,
    pub seen_v: Option<u64>,
}

/// The machine the walk-up card is pinned to: its instance id, its type and the controls it takes
/// (published by engine/frame_cards.rs each frame from `home_actions::controls_of`).
#[derive(Debug, Clone, PartialEq)]
pub struct CardControls {
    pub machine: String,
    pub kind: String,
    pub controls: Controls,
}

/// The actions' state on the GUI (`GuiState.homes.home_acts`).
#[derive(Debug, Clone, Default)]
pub struct HomeActs {
    /// Presses waiting for the judge (drained once a step).
    pub queue: Vec<Pending>,
    /// The last answer each surface got, with what it asked.
    pub answers: Vec<(Surface, Act, Answer)>,
    /// The pinned machine's controls, None with no machine pinned.
    pub card: Option<CardControls>,
    /// How many presses this run has sent, for each press's id.
    pub sent: u64,
}

impl HomeActs {
    /// Queue a press for the judge.
    pub fn send(&mut self, from: Surface, act: Act, seen_v: Option<u64>) {
        self.queue.push(Pending { from, act, seen_v });
    }

    /// A new press's id: unique within this run, which the host's ten minutes of kept answers need.
    pub fn next_id(&mut self) -> String {
        self.sent += 1;
        format!("{}-{}", std::process::id(), self.sent)
    }

    /// Keep the judge's answer to a press from `from`, in place of that surface's last.
    pub fn answered(&mut self, from: Surface, act: Act, answer: Answer) {
        self.answers.retain(|(s, _, _)| *s != from);
        self.answers.push((from, act, answer));
    }

    /// The refusal `from` shows (its last answer, when that was a refusal).
    pub fn refusal(&self, from: Surface) -> Option<&Reason> {
        self.answers.iter().find(|(s, _, _)| *s == from).and_then(|(_, _, a)| match a {
            Answer::Refused { reason } => Some(reason),
            Answer::Done { .. } => None,
        })
    }
}

// ── Words ───────────────────────────────────────────────────────────────────────────────────

/// A recipe's display name from the GUI's recipe list, else its id.
fn recipe_name(state: &GuiState, id: &str) -> String {
    state.acting.craft_recipes.iter().find(|r| r.id == id).map_or_else(|| id.to_string(), |r| r.name.clone())
}

/// An asteroid's name, else its id.
fn asteroid_name(state: &GuiState, id: &str) -> String {
    state.homes.asteroids.iter().find(|a| a.id == id).map_or_else(|| id.to_string(), |a| a.name.clone())
}

/// The machines an action names, in words: a machine's type name, with how many when several.
fn machines_words(state: &GuiState, m: &Machines) -> String {
    use crate::gui::pages::your_home::machine_name;
    match m {
        Machines::Every(kind) => tf("home_acts.every", &[("machine", &machine_name(state, kind))]),
        Machines::Ids(ids) if ids.len() == 1 => machine_kind_of(state, &ids[0]),
        Machines::Ids(ids) => tn("home_acts.machines_n", ids.len() as i64, &[]),
    }
}

/// A machine's type name from its instance id, through the view's folds and the pinned card.
fn machine_kind_of(state: &GuiState, id: &str) -> String {
    use crate::gui::pages::your_home::machine_name;
    let kind = state
        .homes.home_acts
        .card
        .as_ref()
        .filter(|c| c.machine == id)
        .map(|c| c.kind.clone())
        .or_else(|| state.homes.makers.iter().find(|m| m.ids.iter().any(|i| i == id)).map(|m| m.machine.clone()))
        .or_else(|| state.homes.home_view.as_ref().and_then(|v| v.machines.iter().find(|m| m.ids.iter().any(|i| i == id)).map(|m| m.machine.clone())));
    kind.map_or_else(|| id.to_string(), |k| machine_name(state, &k))
}

/// What an action sets, in words ("Smelter: makes Smelt Copper, keeps 12").
pub fn act_words(act: &Act, state: &GuiState) -> String {
    match act {
        Act::Makes { machines, recipe, keep } => {
            let what = match keep {
                Some(k) => tf("home_acts.makes_keeps", &[("recipe", &recipe_name(state, recipe)), ("n", &humanity_core::amount::amount(&made_by(state, recipe), *k))]),
                None => tf("home_acts.makes", &[("recipe", &recipe_name(state, recipe))]),
            };
            humanity_core::i18n::labelled(machines_words(state, machines), what)
        }
        Act::Order { machine, recipe, count } => {
            let what = match count {
                0 => tf("home_acts.order_off", &[("recipe", &recipe_name(state, recipe))]),
                n => tf("home_acts.order_n", &[("recipe", &recipe_name(state, recipe)), ("n", n)]),
            };
            humanity_core::i18n::labelled(machine_kind_of(state, machine), what)
        }
        Act::Power { machines, on } => humanity_core::i18n::labelled(machines_words(state, machines), t(if *on { "home_acts.on" } else { "home_acts.off" })),
        Act::Setpoint { machines, celsius } => humanity_core::i18n::labelled(machines_words(state, machines), tf("home_acts.set_to", &[("n", &format!("{celsius:.0}"))])),
        Act::DroneTrip { target, .. } => tf("home_acts.drone_trip", &[("target", &asteroid_name(state, target))]),
        Act::KeepMining { target: Some(target) } => tf("home_acts.keep_mining", &[("target", &asteroid_name(state, target))]),
        Act::KeepMining { target: None } => t("home_acts.keep_mining_off").to_string(),
    }
}

/// How long ago a game-time instant was, in real time at the view's speed: "just now", "5 minutes
/// ago". Empty with no view to read the clock from.
fn ago(at: f64, state: &GuiState) -> String {
    let Some(v) = state.homes.home_view.as_ref() else { return t("home_acts.just_now").to_string() };
    if v.time_speed <= 0.0 {
        return t("home_acts.just_now").to_string();
    }
    let s = (v.as_of - at).max(0.0) / f64::from(v.time_speed);
    if s >= 90.0 * 60.0 {
        tn("home_acts.hours_ago", (s / 3600.0).round() as i64, &[])
    } else if s >= 90.0 {
        tn("home_acts.minutes_ago", (s / 60.0).round() as i64, &[])
    } else {
        t("home_acts.just_now").to_string()
    }
}

/// A refusal in the judge's words (its key, `Reason::key`), the same on every surface.
pub fn refusal_words(reason: &Reason, state: &GuiState) -> String {
    use crate::gui::pages::your_home::machine_name;
    let key = reason.key();
    match reason {
        Reason::Stale { now, at } => tf(key, &[("what", &act_words(now, state)), ("when", &ago(*at, state))]),
        Reason::NoSuchMachine { machine } => tf(key, &[("machine", &machine_name(state, machine))]),
        Reason::NotInThisHome { machine } => tf(key, &[("machine", &machine_name(state, machine))]),
        Reason::NoSuchControl { machine } => tf(key, &[("machine", &machine_name(state, machine))]),
        Reason::NotItsRecipe { recipe } => tf(key, &[("recipe", &recipe_name(state, recipe))]),
        Reason::KeepOutOfRange { item, max } => tf(key, &[("max", &humanity_core::amount::amount(item, *max))]),
        Reason::SetpointOutOfRange { min, max } => tf(key, &[("min", &format!("{min:.0}")), ("max", &format!("{max:.0}"))]),
        Reason::ListFull { max } => tf(key, &[("max", max)]),
        Reason::NoSuchAsteroid { target } => tf(key, &[("target", target)]),
        Reason::DroneBusy { target } => tf(key, &[("target", &asteroid_name(state, target))]),
        Reason::NotYours | Reason::AdminsDoNotAct | Reason::BadShape | Reason::RateLimited => humanity_core::i18n::t_dyn(key).to_string(),
    }
}

/// The last refusal `from` got, as a warning line (nothing after a done press).
pub fn draw_refusal(ui: &mut Ui, theme: &Theme, state: &GuiState, from: Surface) {
    if let Some(r) = state.homes.home_acts.refusal(from) {
        ui.add(egui::Label::new(RichText::new(refusal_words(r, state)).size(theme.font_size_small).color(theme.warning())).wrap());
    }
}

// ── The shared controls ─────────────────────────────────────────────────────────────────────

/// The next keep target of `item` up or down from `k` (None: no limit): by 1 under 10, 5 under 100,
/// 50 above, in kilograms for a material; down from 1 is no limit, up from no limit is 1.
pub fn keep_step(item: &str, k: Option<u32>, up: bool) -> Option<u32> {
    let unit = humanity_core::amount::whole_unit(item);
    let Some(have) = k else { return up.then_some(unit) };
    let v = have / unit;
    if !up && have <= unit {
        return None;
    }
    let step = if v < 10 || (!up && v == 10) { 1 } else if v < 100 || (!up && v == 100) { 5 } else { 50 };
    Some(if up { (v + step) * unit } else { v.saturating_sub(step).max(1) * unit }.min(max_keep(item)))
}

/// What a recipe is for, the item its machine's keep target counts (empty when unknown).
pub fn made_by(state: &GuiState, recipe: &str) -> String {
    state.acting.craft_recipes.iter().find(|r| r.id == recipe).map_or_else(String::new, |r| r.product.clone())
}

/// A draft value kept beside a control while it is changed, reset when the value it started from
/// changes (the machine was set elsewhere).
fn draft<T: Clone + PartialEq + Send + Sync + 'static>(ui: &Ui, id: egui::Id, current: &T) -> T {
    let kept: Option<(T, T)> = ui.data(|d| d.get_temp(id));
    match kept {
        Some((base, d)) if base == *current => d,
        _ => current.clone(),
    }
}

fn keep_draft<T: Clone + PartialEq + Send + Sync + 'static>(ui: &Ui, id: egui::Id, current: &T, value: T) {
    ui.data_mut(|d| d.insert_temp(id, (current.clone(), value)));
}

/// What an automated machine makes: its recipe, from those of its own station (`options`, id and
/// name). Returns the recipe picked this frame.
pub fn recipe_control(ui: &mut Ui, theme: &Theme, salt: &str, current: &str, options: &[(String, String)]) -> Option<String> {
    let mut picked = current.to_string();
    let shown = options.iter().find(|(id, _)| id == current).map_or_else(|| current.to_string(), |(_, n)| n.clone());
    ui.horizontal(|ui| {
        ui.label(RichText::new(t("home_acts.auto_build")).size(theme.font_size_small).color(theme.text_secondary()));
        egui::ComboBox::from_id_salt(("home_acts_recipe", salt))
            .selected_text(shown)
            .width(170.0)
            .show_ui(ui, |ui| {
                for (id, name) in options {
                    ui.selectable_value(&mut picked, id.clone(), name).hint("home_acts.recipe_option_hint");
                }
            })
            .response
            .hint("home_acts.recipe_hint");
    });
    (picked != current).then_some(picked)
}

/// A − or + beside a value: the universal button, so it is a finger's size on a phone (the plain
/// stepper square is 18 points there; Your home's phone test measures every control).
fn step_button(ui: &mut Ui, theme: &Theme, glyph: &str, enabled: bool, name: &'static str, hint: &'static str) -> bool {
    widgets::Button::secondary(glyph).disabled(!enabled).called(t(name)).hint(hint).show(ui, theme)
}

/// The keep target of `item`: − and + on a draft, then Set. Returns the keep to send (Some(None): no
/// limit).
pub fn keep_control(ui: &mut Ui, theme: &Theme, salt: &str, item: &str, current: Option<u32>) -> Option<Option<u32>> {
    let id = ui.make_persistent_id(("home_acts_keep", salt));
    let mut d = draft(ui, id, &current);
    let mut send = None;
    ui.horizontal(|ui| {
        ui.label(RichText::new(t("home_acts.keep")).size(theme.font_size_small).color(theme.text_secondary()));
        if step_button(ui, theme, "-", d.is_some(), "home_acts.keep_less", "home_acts.keep_less_hint") {
            d = keep_step(item, d, false);
        }
        let words = d.map_or_else(|| t("home_acts.keep_none").to_string(), |k| humanity_core::amount::amount(item, k));
        ui.label(RichText::new(words).size(theme.font_size_body).color(theme.text_primary()));
        if step_button(ui, theme, "+", d != Some(max_keep(item)), "home_acts.keep_more", "home_acts.keep_more_hint") {
            d = keep_step(item, d, true);
        }
        if d != current && widgets::Button::secondary(t("home_acts.set")).hint("home_acts.keep_set_hint").show(ui, theme) {
            send = Some(d);
        }
    });
    keep_draft(ui, id, &current, d);
    send
}

/// How much a press of − or + changes a count on a list: 1 under 10, 5 under 100, 50 above.
fn count_step(n: u32, up: bool) -> u32 {
    let step = if n < 10 || (!up && n == 10) { 1 } else if n < 100 || (!up && n == 100) { 5 } else { 50 };
    if up { (n + step).min(MAX_KEEP) } else { n.saturating_sub(step) }
}

/// A machine's list (`home_actions::Act::Order`): each thing on it, how many are still to be made, a −
/// and + and a button that takes it off. Returns what was pressed.
pub fn list_control(ui: &mut Ui, theme: &Theme, machine: &str, list: &[Listed]) -> Option<Act> {
    let mut send = None;
    if list.is_empty() {
        return None;
    }
    ui.label(RichText::new(t("home_acts.list")).size(theme.font_size_small).color(theme.text_secondary()));
    for o in list {
        let order = |count: u32| Act::Order { machine: machine.to_string(), recipe: o.recipe.clone(), count };
        ui.horizontal_wrapped(|ui| {
            if step_button(ui, theme, "-", o.left > 1, "home_acts.fewer", "home_acts.fewer_hint") {
                send = Some(order(count_step(o.left, false).max(1)));
            }
            ui.label(RichText::new(o.left.to_string()).size(theme.font_size_body).strong().color(theme.text_primary()));
            if step_button(ui, theme, "+", o.left < MAX_KEEP, "home_acts.more", "home_acts.more_hint") {
                send = Some(order(count_step(o.left, true)));
            }
            ui.add(egui::Label::new(RichText::new(&o.name).size(theme.font_size_body).color(theme.text_primary())).wrap());
            if widgets::Button::secondary(t("home_acts.take_off")).hint("home_acts.take_off_hint").show(ui, theme) {
                send = Some(order(0));
            }
        });
    }
    send
}

/// The home's machine that would make `recipe`: of those whose station it is, the one that has it on
/// its list already, else the one with the least on it. Its instance id and its row.
pub fn maker_of<'a>(state: &'a GuiState, station: &str, recipe: &str) -> Option<(&'a str, &'a AutoMachine)> {
    let kind = station.strip_suffix("_0").unwrap_or(station);
    state
        .homes
        .makers
        .iter()
        .filter(|m| m.machine == kind)
        .min_by_key(|m| (!m.list.iter().any(|o| o.recipe == recipe), m.list.iter().map(|o| o.left).sum::<u32>()))
        .and_then(|m| Some((m.ids.first()?.as_str(), m)))
}

/// How many of a recipe to put on its machine's list, and the button that does it. Returns the act.
pub fn order_control(ui: &mut Ui, theme: &Theme, machine: &str, recipe: &crate::gui::GuiRecipe, listed: u32) -> Option<Act> {
    let id = ui.make_persistent_id(("home_acts_order", &recipe.id));
    let mut n: u32 = ui.data(|d| d.get_temp(id)).unwrap_or(1);
    let mut send = None;
    ui.horizontal_wrapped(|ui| {
        if step_button(ui, theme, "-", n > 1, "home_acts.fewer", "home_acts.fewer_hint") {
            n = count_step(n, false).max(1);
        }
        ui.label(RichText::new(n.to_string()).size(theme.font_size_body).strong().color(theme.text_primary()));
        if step_button(ui, theme, "+", n < MAX_KEEP, "home_acts.more", "home_acts.more_hint") {
            n = count_step(n, true);
        }
        // The one way to make a print; beside the Craft button for what a person can make too.
        let pressed = if recipe.takes_apart() {
            widgets::Button::primary(t("home_acts.order_recycle")).hint("home_acts.order_recycle_hint").show(ui, theme)
        } else if recipe.by_machine {
            widgets::Button::primary(t("home_acts.order_print")).hint("home_acts.order_hint").show(ui, theme)
        } else {
            widgets::Button::secondary(t("home_acts.order")).hint("home_acts.order_hint").show(ui, theme)
        };
        if pressed {
            send = Some(Act::Order { machine: machine.to_string(), recipe: recipe.id.clone(), count: listed.saturating_add(n).min(MAX_KEEP) });
            n = 1;
        }
    });
    ui.data_mut(|d| d.insert_temp(id, n));
    send
}

/// The thermostat: − and + by a degree on a draft within its range, then Set. Returns the setpoint to
/// send.
pub fn setpoint_control(ui: &mut Ui, theme: &Theme, salt: &str, current: f32, lo: f32, hi: f32) -> Option<f32> {
    let id = ui.make_persistent_id(("home_acts_setpoint", salt));
    let mut d: f32 = draft(ui, id, &current);
    let mut send = None;
    ui.horizontal(|ui| {
        ui.label(RichText::new(t("home_acts.thermostat")).size(theme.font_size_small).color(theme.text_secondary()));
        if step_button(ui, theme, "-", d > lo, "home_acts.colder", "home_acts.colder_hint") {
            d = (d - 1.0).max(lo);
        }
        ui.label(RichText::new(tf("home_acts.celsius", &[("n", &format!("{d:.0}"))])).size(theme.font_size_body).color(theme.text_primary()));
        if step_button(ui, theme, "+", d < hi, "home_acts.warmer", "home_acts.warmer_hint") {
            d = (d + 1.0).min(hi);
        }
        if d != current && widgets::Button::secondary(t("home_acts.set")).hint("home_acts.setpoint_set_hint").show(ui, theme) {
            send = Some(d);
        }
    });
    keep_draft(ui, id, &current, d);
    send
}

/// A switch: `on` of `count` machines are on; Turn on while any is off, Turn off while any is on.
/// Returns the target pressed.
pub fn power_control(ui: &mut Ui, theme: &Theme, on: u32, count: u32) -> Option<bool> {
    let mut send = None;
    ui.horizontal_wrapped(|ui| {
        let words = if count == 1 {
            t(if on == 1 { "home_acts.on" } else { "home_acts.off" }).to_string()
        } else {
            tf("home_acts.on_of", &[("on", &on), ("n", &count)])
        };
        ui.label(RichText::new(words).size(theme.font_size_body).color(theme.text_primary()));
        if on < count && widgets::Button::secondary(t("home_acts.turn_on")).hint("home_acts.turn_on_hint").show(ui, theme) {
            send = Some(true);
        }
        if on > 0 && widgets::Button::secondary(t("home_acts.turn_off")).hint("home_acts.turn_off_hint").show(ui, theme) {
            send = Some(false);
        }
    });
    send
}

/// The recipes an automated machine of type `kind` may be set to make, by name: its own station's,
/// the station of the recipe its data runs it on (the household's catalog), as the judge decides it
/// (`home_actions::recipes_for`). Empty when the catalog does not have the type (a view sent to a
/// phone names it from the shipped data in rung 6).
pub fn station_options(state: &GuiState, kind: &str) -> Vec<(String, String)> {
    let Some(default) = state.homes.home_machines.as_ref().and_then(|h| h.catalog.get(kind)).and_then(|d| d.auto_recipe.clone()) else {
        return Vec::new();
    };
    let Some(station) = state.acting.craft_recipes.iter().find(|r| r.id == default).map(|r| r.station_required.clone()).filter(|s| !s.is_empty()) else {
        return Vec::new();
    };
    let mut out: Vec<(String, String)> = state.acting.craft_recipes.iter().filter(|r| r.station_required == station).map(|r| (r.id.clone(), r.name.clone())).collect();
    // What its data runs it on is first: a printer's "Print to Order", before everything it prints.
    out.sort_by(|a, b| (a.0 != default).cmp(&(b.0 != default)).then_with(|| a.1.cmp(&b.1)).then_with(|| a.0.cmp(&b.0)));
    out
}

/// The walk-up card's controls for the machine it is pinned to (the recipe dropdown is drawn by the
/// card itself, from the options frame_cards publishes): its keep target, its switch and its
/// thermostat, each sent through the judge, and the card's last refusal.
pub fn draw_card_controls(ui: &mut Ui, theme: &Theme, state: &mut GuiState) {
    let Some(card) = state.homes.home_acts.card.clone() else { return };
    let one = || Machines::Ids(vec![card.machine.clone()]);
    if let Some((recipe, keep)) = &card.controls.makes {
        // A machine that only works through its list keeps nothing in stock.
        let item = made_by(state, recipe);
        if !item.is_empty() {
            if let Some(k) = keep_control(ui, theme, &card.machine, &item, *keep) {
                state.homes.home_acts.send(Surface::Card, Act::Makes { machines: one(), recipe: recipe.clone(), keep: k }, None);
            }
        }
        let list = state.homes.makers.iter().find(|m| m.ids.contains(&card.machine)).map(|m| m.list.clone()).unwrap_or_default();
        if list.is_empty() {
            ui.label(RichText::new(t("home_acts.list_empty")).size(theme.font_size_small).color(theme.text_muted()));
        } else if let Some(act) = list_control(ui, theme, &card.machine, &list) {
            state.homes.home_acts.send(Surface::Card, act, None);
        }
    }
    if let Some(on) = card.controls.on {
        if let Some(target) = power_control(ui, theme, u32::from(on), 1) {
            state.homes.home_acts.send(Surface::Card, Act::Power { machines: one(), on: target }, None);
        }
    }
    if let Some((set, lo, hi)) = card.controls.setpoint {
        if let Some(c) = setpoint_control(ui, theme, &card.machine, set, lo, hi) {
            state.homes.home_acts.send(Surface::Card, Act::Setpoint { machines: one(), celsius: c }, None);
        }
    }
    draw_refusal(ui, theme, state, Surface::Card);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The keep steps go by 1 under 10, 5 under 100 and 50 above, down from 1 to no limit and up from
    /// no limit to 1, never past the judge's cap. Seen red 2026-11-29 with the step at 10 taken as 5
    /// going down: "10 down is Some(5)".
    #[test]
    fn the_keep_steps_are_the_judges_range() {
        const ITEM: &str = "iron_ore_0";
        assert_eq!(keep_step(ITEM, None, true), Some(1));
        assert_eq!(keep_step(ITEM, Some(1), false), None, "down from 1 is no limit");
        assert_eq!(keep_step(ITEM, Some(9), true), Some(10));
        assert_eq!(keep_step(ITEM, Some(10), false), Some(9), "10 down is {:?}", keep_step(ITEM, Some(10), false));
        assert_eq!(keep_step(ITEM, Some(10), true), Some(15));
        assert_eq!(keep_step(ITEM, Some(100), false), Some(95));
        assert_eq!(keep_step(ITEM, Some(100), true), Some(150));
        assert_eq!(keep_step(ITEM, Some(max_keep(ITEM)), true), Some(max_keep(ITEM)));
        // A material goes by the kilogram, over the same range.
        const STEEL: &str = "steel_beads_g";
        assert_eq!(keep_step(STEEL, None, true), Some(1_000));
        assert_eq!(keep_step(STEEL, Some(1_000), false), None);
        assert_eq!(keep_step(STEEL, Some(10_000), true), Some(15_000));
        assert_eq!(keep_step(STEEL, Some(max_keep(STEEL)), true), Some(9_999_000), "9,999 kg");
    }
}
