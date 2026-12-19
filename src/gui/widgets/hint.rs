//! A plain-language hint on every control (the ELI5 mandate, docs/PRIORITIES.md
//! TIER 3, 2026-10-22): what this button, box or slider does, in words a person
//! new to computers understands, shown when the pointer rests on it.
//!
//! The words come from `data/i18n/en.json` by KEY (a hint is words like any
//! other, so it is translated like any other), and the person's hint mode
//! (Settings > Appearance, `HintDisplay`) decides whether they show: Full and
//! Hover show them, Off hides them for someone who knows the app. The website's
//! twin is `data-i18n-tip` / `data-tip-desc` read by `web/shared/shell.js`.
//!
//! Three ways to give a control its hint:
//!
//! ```ignore
//! use crate::gui::widgets::hint::Hint;
//! ui.button(t("notes.new")).hint("notes.new_hint");                 // any Response
//! Button::primary(t("notes.save")).hint("notes.save_hint").show(ui, theme);
//! with_hint(ui, "settings.nav_preview_desc", |ui| widgets::toggle(ui, theme, label, &mut v));
//! ```
//!
//! `with_hint` is for the project's helpers that return `bool` rather than a
//! `Response` (`toggle`, `labeled_slider`, `custom_checkbox`, `search_bar`,
//! `compact_button`, `stepper_button`, the `*_button` functions): the helper
//! takes the waiting hint and puts it on the control it draws, and on its
//! label too. `tests/i18n_lint.rs` counts every control without a hint, page by
//! page, and that count only goes down.

use egui::{Id, Response, Ui};

use crate::gui::HintDisplay;

const MODE_ID: &str = "hos_hint_display";
const PENDING_ID: &str = "hos_pending_hint";

/// Set this frame's hint mode on a context (the page dispatch does it once per
/// frame from `state.settings.hint_display`). A context never told shows hints.
pub fn set_mode(ctx: &egui::Context, mode: HintDisplay) {
    ctx.data_mut(|d| d.insert_temp(Id::unique(MODE_ID), mode));
}

/// The hint mode in force on this context.
pub fn mode(ctx: &egui::Context) -> HintDisplay {
    ctx.data(|d| d.get_temp::<HintDisplay>(Id::unique(MODE_ID))).unwrap_or_default()
}

/// Are hints shown on this context?
pub fn shown(ctx: &egui::Context) -> bool {
    !matches!(mode(ctx), HintDisplay::Off)
}

/// Hints on a `Response`.
pub trait Hint {
    /// Show the words of `key` (from `data/i18n/`) when the pointer rests on
    /// this control, also while it is disabled (where saying what it would do,
    /// and why it cannot yet, matters most).
    fn hint(self, key: &'static str) -> Response;
    /// `hint` for a key built at run time (one per item in a list).
    fn hint_dyn(self, key: &str) -> Response;
    /// `hint`, opening below the line `y` (window points) at the control's x instead of just
    /// under the control, for a control in a band whose neighbours under it must stay uncovered:
    /// the top menu's two rows ([`below`]). Returns the control's own response.
    fn hint_below(self, y: f32, key: &'static str) -> Response;
    /// `hint_below` for a key built at run time.
    fn hint_dyn_below(self, y: f32, key: &str) -> Response;
}

impl Hint for Response {
    fn hint(self, key: &'static str) -> Response {
        show_words(self, humanity_core::i18n::t(key))
    }
    fn hint_dyn(self, key: &str) -> Response {
        show_words(self, humanity_core::i18n::t_dyn(key))
    }
    fn hint_below(self, y: f32, key: &'static str) -> Response {
        show_words(below(&self, y), humanity_core::i18n::t(key));
        self
    }
    fn hint_dyn_below(self, y: f32, key: &str) -> Response {
        show_words(below(&self, y), humanity_core::i18n::t_dyn(key));
        self
    }
}

/// A copy of a control's response for its hint, so the hint opens below the line `y` at the
/// control's x (the operator, 2026-11-04, from a screenshot of the top menu: "The tooltip popup
/// blocks the secondary top menu buttons."). egui opens a hint just under the rect of the response
/// it is given, so a primary-row button's hint covered the secondary row, the very buttons the
/// pointer goes to next; this copy's rect sits at `y`. The words, the hint mode and the hint on
/// keyboard focus are the same as `hint`'s; the control keeps its own response for its click and
/// its drop-down (which opens under the control itself).
///
/// The rect egui reads also decides how long a hint stays up. An ENABLED control's copy is a line
/// with no height, because egui keeps an open hint while the pointer is inside the rect: a rect
/// reaching down to `y` would keep a top-menu category's hint up while the pointer is on the
/// secondary button under it, whose own hint then could not show (egui shows one hint at a time per
/// layer). A DISABLED control's hint shows only while the pointer is inside the rect, so its copy
/// keeps the control and reaches down to `y` (under the top menu's Back and Forward the secondary
/// row is empty: it starts after them).
///
/// Since egui 0.32 a hint opens under the response's `interact_rect` (and stays up while the
/// pointer is in its `rect`), so the copy moves both.
pub fn below(resp: &Response, y: f32) -> Response {
    let top = if resp.enabled() { y } else { resp.rect.top().min(y) };
    let mut tip = resp.clone();
    tip.rect = egui::Rect::from_x_y_ranges(resp.rect.x_range(), top..=y);
    tip.interact_rect = tip.rect;
    tip
}

/// Put words on a response as its hover hint, unless hints are off.
pub(crate) fn show_words(resp: Response, words: &str) -> Response {
    if words.is_empty() || !shown(&resp.ctx) {
        return resp;
    }
    let resp = resp.on_hover_text(words).on_disabled_hover_text(words);
    show_on_focus(&resp, words);
    resp
}

/// The hint of a control the KEYBOARD has reached (WCAG 1.4.13 and 2.1.1; the
/// accessibility audit, docs/design/wcag-audit-2026-10-23.md): a person who moves
/// with Tab gets the same plain words a mouse user gets by resting the pointer.
/// egui gives a button, a box or a slider focus only through the keyboard (a click
/// does not focus it), so focus means Tab. Not on a text box, so nothing sits under
/// the line someone is typing (a text box keeps an edit state; egui's own
/// `wants_keyboard_input` is true for ANY focused widget, so it cannot tell them apart).
pub(crate) fn show_on_focus(resp: &Response, words: &str) {
    if words.is_empty() || !resp.has_focus() || resp.hovered() {
        return;
    }
    if egui::widgets::text_edit::TextEditState::load(&resp.ctx, resp.id).is_some() {
        return;
    }
    resp.show_tooltip_text(words);
}

const NAME_ID: &str = "hos_pending_control_name";

/// Draw `f` with a name for the control inside it: the words of the row it sits in
/// (`settings_row`), so a box or a slider that paints itself can tell a screen reader
/// what it is (WCAG 4.1.2). Like `with_hint`, it lasts the scope of `f`.
pub fn with_name<R>(ui: &mut Ui, name: &str, f: impl FnOnce(&mut Ui) -> R) -> R {
    let before = pending_name(ui);
    ui.ctx().data_mut(|d| d.insert_temp(Id::unique(NAME_ID), Some(name.to_string())));
    let r = f(ui);
    ui.ctx().data_mut(|d| d.insert_temp(Id::unique(NAME_ID), before));
    r
}

/// Name and hint the keyboard stops an egui `ScrollArea` makes for itself (WCAG 4.1.2
/// and 2.1.1). Once its content is larger than the area, egui makes the scroll bar a
/// Tab stop, and with drag-to-scroll the content too, with no name and no hint, so a
/// keyboard user lands on silence (found 2026-10-30, when the Tasks page's Todo
/// column first overflowed in the a11y walk). Call it after `show`, with the output's
/// `id`; the ids are egui's own (`scroll_area.rs`: `id.with("area")` for the content,
/// `id.with(d)` for each bar, the same from 0.31 to 0.38). Nothing happens while the area
/// does not scroll.
pub fn name_scroll_area(ui: &Ui, area: Id, name: &str, hint_key: &'static str) {
    let words = humanity_core::i18n::t(hint_key);
    for id in [area.with("area"), area.with(0usize), area.with(1usize)] {
        if let Some(resp) = ui.ctx().read_response(id) {
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Unknown, true, name));
            if shown(ui.ctx()) {
                show_on_focus(&resp, words);
            }
        }
    }
}

const PANEL_EDGE_ID: &str = "hos_focused_panel_edge";

/// The hint of a panel's edge the KEYBOARD has reached (WCAG 2.1.1). A resizable panel's edge has
/// been a Tab stop since before egui 0.37, nameless; 0.37 names it for screen readers, a splitter
/// called "Resize panel" (egui's words), and a named stop shows its hint on focus like every other.
/// egui draws the edge itself, so its response is only found by its id: the edge says what it is as
/// it takes focus (a `FocusGained` with the splitter role in this pass's output), and while that
/// one keeps focus its hint shows. Call once a pass, after the page's panels (the page dispatch).
pub(crate) fn panel_edges(ctx: &egui::Context) {
    let Some(focused) = ctx.memory(|m| m.focused()) else { return };
    let key = Id::unique(PANEL_EDGE_ID);
    let gained = ctx.output(|o| o.events.iter().any(|e| matches!(e, egui::output::OutputEvent::FocusGained(i) if i.role == egui::Role::Splitter)));
    if gained {
        ctx.data_mut(|d| d.insert_temp(key, focused));
    }
    if ctx.data(|d| d.get_temp::<Id>(key)) != Some(focused) || !shown(ctx) {
        return;
    }
    if let Some(edge) = ctx.read_response(focused) {
        show_on_focus(&edge, humanity_core::i18n::t("common.panel_edge_hint"));
    }
}

/// The name waiting for the control being drawn, or "" when there is none.
pub(crate) fn pending_name(ui: &Ui) -> Option<String> {
    ui.ctx().data(|d| d.get_temp::<Option<String>>(Id::unique(NAME_ID))).flatten()
}

/// Draw `f` with a hint for the project controls inside it (see the module
/// doc): a helper such as `toggle` puts it on its box AND its label, and
/// `labeled_slider_entry` on its track and its number box, because they are one
/// control to the person. Wrap ONE control; the hint is gone after `f`.
pub fn with_hint<R>(ui: &mut Ui, key: &'static str, f: impl FnOnce(&mut Ui) -> R) -> R {
    let before = pending(ui);
    ui.ctx().data_mut(|d| d.insert_temp(Id::unique(PENDING_ID), Some(key)));
    let r = f(ui);
    ui.ctx().data_mut(|d| d.insert_temp(Id::unique(PENDING_ID), before));
    r
}

/// Draw `f` with no hint waiting: the inside of a control that took the waiting
/// hint for itself (a collapsible section's header) is not that control.
pub(crate) fn without_pending<R>(ui: &mut Ui, f: impl FnOnce(&mut Ui) -> R) -> R {
    let before = pending(ui);
    ui.ctx().data_mut(|d| d.insert_temp(Id::unique(PENDING_ID), None::<&'static str>));
    let r = f(ui);
    ui.ctx().data_mut(|d| d.insert_temp(Id::unique(PENDING_ID), before));
    r
}

/// The hint waiting for the controls being drawn, if any.
pub(crate) fn pending(ui: &Ui) -> Option<&'static str> {
    ui.ctx().data(|d| d.get_temp::<Option<&'static str>>(Id::unique(PENDING_ID))).flatten()
}

/// Give a freshly drawn part of a control the waiting hint, if there is one.
pub(crate) fn apply_pending(ui: &Ui, resp: Response) -> Response {
    match pending(ui) {
        Some(key) => resp.hint(key),
        None => resp,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(ctx: &egui::Context, pos: egui::Pos2, f: &mut dyn FnMut(&mut Ui)) {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(400.0, 300.0))),
            events: vec![egui::Event::PointerMoved(pos)],
            ..Default::default()
        };
        let _ = ctx.run_pass(input, |ctx| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| f(ui)));
        });
    }

    /// Is any tooltip layer showing on this context?
    fn tooltip_up(ctx: &egui::Context) -> bool {
        ctx.memory(|m| m.areas().visible_layer_ids().iter().any(|l| l.order == egui::Order::Tooltip))
    }

    /// Rest the pointer on a hinted button and see whether a tooltip comes up,
    /// in each hint mode. The words are the shipped English for the key.
    fn hover_shows_tip(mode: HintDisplay) -> bool {
        let ctx = crate::gui::headless::context();
        ctx.global_style_mut(|s| {
            s.interaction.tooltip_delay = 0.0;
            s.interaction.show_tooltips_only_when_still = false;
        });
        let rect = std::cell::Cell::new(egui::Rect::NOTHING);
        let mut draw = |ui: &mut Ui| {
            set_mode(ui.ctx(), mode);
            rect.set(ui.button("X").hint("settings.language_hint").rect);
        };
        frame(&ctx, egui::pos2(-10.0, -10.0), &mut draw);
        let at = rect.get().center();
        for _ in 0..3 {
            frame(&ctx, at, &mut draw);
        }
        tooltip_up(&ctx)
    }

    /// A person who moves with Tab gets the hint too (WCAG 1.4.13, the accessibility
    /// audit): Tab onto a hinted button with the pointer nowhere near it, and the hint
    /// comes up; with hints Off it does not.
    #[test]
    fn a_hint_shows_on_keyboard_focus_unless_hints_are_off() {
        for (mode, want) in [(HintDisplay::Full, true), (HintDisplay::Hover, true), (HintDisplay::Off, false)] {
            let ctx = crate::gui::headless::context();
            ctx.global_style_mut(|s| {
                s.interaction.tooltip_delay = 0.0;
                s.interaction.show_tooltips_only_when_still = false;
            });
            let run = |events: Vec<egui::Event>| {
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(400.0, 300.0))),
                    events,
                    ..Default::default()
                };
                let _ = ctx.run_pass(input, |ctx| {
                    ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| {
                        set_mode(ui.ctx(), mode);
                        ui.button("X").hint("settings.language_hint");
                    }));
                });
            };
            let tab = |pressed| egui::Event::Key {
                key: egui::Key::Tab,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            };
            run(Vec::new());
            run(vec![tab(true), tab(false)]);
            run(Vec::new());
            run(Vec::new());
            assert!(ctx.memory(|m| m.focused()).is_some(), "Tab reached the button ({mode:?})");
            assert_eq!(tooltip_up(&ctx), want, "the hint on keyboard focus ({mode:?})");
        }
    }

    #[test]
    fn a_hint_shows_on_hover_unless_hints_are_off() {
        assert!(hover_shows_tip(HintDisplay::Full), "Full shows the hint");
        assert!(hover_shows_tip(HintDisplay::Hover), "Hover shows the hint");
        assert!(!hover_shows_tip(HintDisplay::Off), "Off hides it");
    }

    #[test]
    fn a_waiting_hint_lasts_its_scope_and_no_longer() {
        let ctx = crate::gui::headless::context();
        let _ = ctx.run_pass(egui::RawInput::default(), |ctx| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| {
                assert_eq!(pending(ui), None);
                with_hint(ui, "settings.language_hint", |ui| {
                    assert_eq!(pending(ui), Some("settings.language_hint"));
                    with_hint(ui, "nav.home", |ui| assert_eq!(pending(ui), Some("nav.home")));
                    assert_eq!(pending(ui), Some("settings.language_hint"), "an inner scope gives the outer one back");
                });
                assert_eq!(pending(ui), None, "the hint does not leak past its scope");
            }));
        });
    }
}
