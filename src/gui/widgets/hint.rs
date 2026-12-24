//! A plain-language hint on every control (the ELI5 mandate, docs/PRIORITIES.md
//! TIER 3, 2026-10-22): what this button, box or slider does, in words a person
//! new to computers understands, shown when the pointer rests on it.
//!
//! The words come from `data/i18n/en.json` by KEY (a hint is words like any
//! other, so it is translated like any other), and the person's hint mode
//! (Settings > Basics, `HintDisplay`) decides whether they show: Full and
//! Hover show them, Off hides them for someone who knows the app. The website's
//! twin is `data-i18n-tip` / `data-tip-desc` read by `web/shared/shell.js`.
//!
//! Three ways to give a control its hint:
//!
//! ```ignore
//! use crate::gui::widgets::hint::Hint;
//! ui.button(t("notes.new")).hint("notes.new_hint");                 // any Response
//! Button::primary(t("notes.save")).hint("notes.save_hint").show(ui, theme);
//! with_hint(ui, "theme_page.corners.nav_preview_desc", |ui| widgets::toggle(ui, theme, label, &mut v));
//! ```
//!
//! **A control that shows no words opens its hint with its name, in bold** (operator, 2026-12-22:
//! "When a user mouses over an icon and it shows the description of the button, it should also show
//! the name of the button first in bold letters that way they know the name."): an icon, a "+", a
//! "?" says `.called(name)` just before its hint. A control with its name on it does not: the
//! person is reading it. With hints Off the name still shows, alone, since nothing else says what
//! the picture is (the website's Off does the same). `widgets/hint_tests.rs` draws every page and
//! fails on a hinted control with no words on it and no name.
//!
//! ```ignore
//! resp.called(t("nav.back")).hint("nav.back_hint");                              // any Response
//! Button::secondary("+").called(t("stuff.more")).hint("stuff.more_hint").show(ui, theme);
//! ```
//!
//! While Tab is held, the four corners say every name and hint at once ([`all`], 2026-12-23).
//!
//! `with_hint` is for the project's helpers that return `bool` rather than a
//! `Response` (`toggle`, `labeled_slider`, `custom_checkbox`, `search_bar`,
//! `compact_button`, `stepper_button`, the `*_button` functions): the helper
//! takes the waiting hint and puts it on the control it draws, and on its
//! label too. `tests/i18n_lint.rs` counts every control without a hint, page by
//! page, and that count only goes down.

use egui::{Id, Response, Ui};

use crate::gui::theme::Tint;
use crate::gui::HintDisplay;

pub mod all;

const MODE_ID: &str = "hos_hint_display";
const PENDING_ID: &str = "hos_pending_hint";
const CALLED_ID: &str = "hos_control_called";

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

/// The name of a triangle or an arrow that folds something: what a press does to it now.
pub fn fold_word(folded: bool) -> &'static str {
    humanity_core::i18n::t(if folded { "common.unfold" } else { "common.fold" })
}

/// Hints on a `Response`.
pub trait Hint {
    /// What this control is called, for one that shows no words of its own (an icon, a "+"): its
    /// hint opens with it in bold. Say it just before the hint, in the same frame. A screen reader
    /// reads it as the control's name too.
    fn called(self, name: &str) -> Response;
    /// What this control is called in the list while Tab is held ([`all`]), for one whose button shows
    /// something else (the clock: the time).
    fn known_as(self, name: &str) -> Response;
    /// The picture this control shows, by its file's name (data/gui/icons/): what stands beside its name
    /// while Tab is held ([`all`]). Said, like its name, before its hint.
    fn pictured(self, icon: &str) -> Response;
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
    /// `hint_dyn`, at once and on one line, its `pivot` corner or side at the point `at`: for the
    /// four corners of the window and the icons down its sides ([`line`]).
    fn hint_at(self, at: egui::Pos2, pivot: egui::Align2, tint: Tint, key: &str) -> Response;
}

impl Hint for Response {
    fn called(self, name: &str) -> Response {
        if self.ctx.has_accesskit_node(self.id) {
            self.ctx.accesskit_node_builder(self.id, |node| node.set_label(name));
        }
        // Kept for its hint only where one can open: under the pointer (a disabled control too) or
        // holding the keyboard. The pass it was said in goes with it, so a button that stops being
        // an icon (the menu's "How buttons show") stops being named the same frame.
        let watched = self.contains_pointer() || self.has_focus() || all::on(&self.ctx);
        #[cfg(test)]
        let watched = watched || audit::on(&self.ctx);
        if watched {
            let pass = self.ctx.cumulative_pass_nr();
            self.ctx.data_mut(|d| d.insert_temp(Id::unique(CALLED_ID), (self.id, pass, name.to_string())));
        }
        self
    }
    fn known_as(self, name: &str) -> Response {
        all::say(&self, name);
        self
    }
    fn pictured(self, icon: &str) -> Response {
        all::drawn(&self, || super::icons::named(icon));
        self
    }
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
    fn hint_at(self, at: egui::Pos2, pivot: egui::Align2, tint: Tint, key: &str) -> Response {
        line(&self, at, pivot, tint, humanity_core::i18n::t_dyn(key));
        self
    }
}

/// Where the line a control's hint shows on is kept ([`line`]), and which control's it is.
pub(crate) const LINE_ID: &str = "hos_hint_line";
/// Between the name and what the control does, and inside the line's ends.
const LINE_GAP: f32 = 14.0;
/// Over and under the words, inside the line.
const LINE_PAD: f32 = 6.0;
/// The widest a line's description gets before it wraps, in points and as a share of the window.
const LINE_WIDEST: f32 = 880.0;
const LINE_SHARE: f32 = 0.45;
/// The name over what the control does: a size up, and what follows a shade quieter ([`Tint::quiet`]), so
/// the name is read first (the website's line: 15 points over 13).
const LINE_NAME: f32 = 1.15;

/// Whose hint the line shows, in which pass, under the pointer or for the keyboard, and whether a press
/// has shut it (until the pointer leaves).
#[derive(Clone, Copy)]
struct Shown {
    id: Id,
    pass: u64,
    pointer: bool,
    shut: bool,
}

/// A hint on ONE LINE (the operator, 2026-12-22, for the icons down the window's sides: "Icons can be by
/// themselves, mouse over shows horizontal text then description continue right."): the control's name in
/// bold when it was `called`, and what it does after it, as if the icon's own row went on into the page.
/// With the `pivot` on the right (an icon at the window's right side) it runs leftward, the name still
/// next to its icon. It is there the moment the pointer is on the control, or the keyboard, and gone the
/// moment it leaves; one line at a time, the pointer's first; a press shuts it. It is in its button's own
/// colours (`tint`; 13.34, the operator, 2026-12-24: "Color code the tooltips to its button."). Painted
/// (`painted_card`), so it takes no click from what is under it. While Tab is held, every control's
/// shows at once ([`all`]).
fn line(resp: &Response, at: egui::Pos2, pivot: egui::Align2, tint: Tint, words: &str) {
    let ctx = &resp.ctx;
    let name = name_of(resp);
    let all = all::on(ctx);
    let words = if all || shown(ctx) { words } else { "" };
    #[cfg(test)]
    audit::note(resp, name.as_deref(), words);
    if !words.is_empty() && ctx.has_accesskit_node(resp.id) {
        ctx.accesskit_node_builder(resp.id, |node| node.set_description(words));
    }
    if all {
        all::tell(resp, at, pivot, tint, name, words);
        return;
    }
    // A disabled control is never "hovered" to egui; what it would do is worth saying all the same.
    let pointer = if resp.enabled() { resp.hovered() } else { resp.contains_pointer() };
    if (name.is_none() && words.is_empty()) || !(pointer || opens_on_focus(resp)) {
        return;
    }
    let key = Id::unique(LINE_ID);
    let pass = ctx.cumulative_pass_nr();
    let last = ctx.data(|d| d.get_temp::<Shown>(key)).filter(|s| s.pass + 1 >= pass);
    if !pointer && last.is_some_and(|s| s.pointer && s.id != resp.id) {
        return;
    }
    let shut = pointer && (ctx.input(|i| i.pointer.any_down()) || last.is_some_and(|s| s.id == resp.id && s.shut));
    ctx.data_mut(|d| d.insert_temp(key, Shown { id: resp.id, pass, pointer, shut }));
    if shut {
        return;
    }
    Face::of(ctx).line(ctx, key, LineOf { at, pivot, tint, tall: resp.rect.height(), name: name.as_deref(), words }, None);
}

/// One control's line: where it opens and which of its corners or sides stands there, its button's
/// colours, how tall that button is, and what it says.
struct LineOf<'a> {
    at: egui::Pos2,
    pivot: egui::Align2,
    tint: Tint,
    tall: f32,
    name: Option<&'a str>,
    words: &'a str,
}

/// How a line looks but for its colours ([`Tint`]): its card, its words' font and the name's.
struct Face {
    frame: egui::Frame,
    font: egui::FontId,
    big: egui::FontId,
}

impl Face {
    fn of(ctx: &egui::Context) -> Self {
        let style = ctx.global_style();
        let font = egui::TextStyle::Body.resolve(&style);
        Face {
            frame: egui::Frame::popup(&style).inner_margin(egui::Margin::symmetric(LINE_GAP as i8, LINE_PAD as i8)),
            big: egui::FontId::new(font.size * LINE_NAME, font.family.clone()),
            font,
        }
    }

    /// The card in a button's colours.
    fn card(&self, tint: Tint) -> egui::Frame {
        self.frame.fill(tint.ground).stroke(egui::Stroke::new(self.frame.stroke.width, tint.edge))
    }

    /// A name laid out in `ink`, and how wide it is painted in bold.
    fn name(&self, ctx: &egui::Context, name: &str, ink: egui::Color32) -> std::sync::Arc<egui::Galley> {
        ctx.fonts_mut(|f| f.layout_no_wrap(name.to_string(), self.big.clone(), ink))
    }
    fn bold_width(&self, name: &egui::Galley) -> f32 {
        name.size().x + (self.big.size * BOLD).max(1.0)
    }

    /// What a control does in `ink`, `wide` at most, on `rows` rows at most ("…" past them). `right`: its rows
    /// end level at the right, and it is painted by its right end.
    fn words(&self, ctx: &egui::Context, words: &str, ink: egui::Color32, wide: f32, rows: usize, right: bool) -> std::sync::Arc<egui::Galley> {
        let mut job = egui::text::LayoutJob::simple(words.to_string(), self.font.clone(), ink, wide);
        job.wrap.max_rows = rows;
        if right {
            job.halign = egui::Align::RIGHT;
        }
        ctx.fonts_mut(|f| f.layout_job(job))
    }

    /// Paint one control's line under the id `key`; where it went. `within`: the widest it may be, on no
    /// more rows than its button is tall (every line at once, [`all`]); by itself it has the room it needs.
    fn line(&self, ctx: &egui::Context, key: Id, of: LineOf, within: Option<f32>) -> egui::Rect {
        use super::painted_card::{PaintedCard, Place};
        let tint = of.tint;
        let mut frame = self.card(tint);
        let edge = frame.stroke.width;
        let right = of.pivot.x() == egui::Align::RIGHT;
        let name = of.name.map(|n| self.name(ctx, n, tint.ink));
        let bold = name.as_ref().map_or(0.0, |g| self.bold_width(g));
        let gap = if name.is_some() && !of.words.is_empty() { LINE_GAP } else { 0.0 };
        let (widest, rows) = match within {
            Some(all) => {
                let row = ctx.fonts_mut(|f| f.row_height(&self.font)).max(1.0);
                ((all - 2.0 * (LINE_GAP + edge) - bold - gap).max(LINE_GAP), (((of.tall - 2.0 * edge) / row) as usize).max(1))
            }
            None => (LINE_WIDEST.min(ctx.content_rect().width() * LINE_SHARE), usize::MAX),
        };
        let words = (!of.words.is_empty()).then(|| self.words(ctx, of.words, tint.quiet, widest, rows, right));
        let said = words.as_ref().map_or(0.0, |g| g.size().x);
        let text = name.iter().chain(&words).map(|g| g.size().y).fold(0.0, f32::max);
        if within.is_some() {
            // Two rows of words stay inside their button's own row, so no line lies over the next.
            let pad = ((of.tall - text) * 0.5 - edge).clamp(0.0, LINE_PAD);
            frame = frame.inner_margin(egui::Margin::symmetric(LINE_GAP as i8, pad as i8));
        }
        let mut least = 0.0;
        if of.pivot.y() == egui::Align::Center {
            // Level with an icon: as tall as its button, square and without a shadow where the two meet, so
            // it reads as the button's own row going on.
            least = of.tall - frame.inner_margin.sum().y - 2.0 * edge;
            frame.shadow = egui::Shadow::NONE;
            let round = frame.corner_radius;
            frame.corner_radius = if right { egui::CornerRadius { ne: 0, se: 0, ..round } } else { egui::CornerRadius { nw: 0, sw: 0, ..round } };
        }
        let size = self.big.size;
        PaintedCard::new(frame)
            .block(egui::vec2(bold + gap + said, text.max(least)), move |p, r| {
                let y = |g: &egui::Galley| r.center().y - g.size().y * 0.5;
                if let Some(g) = name {
                    let x = if right { r.right() - bold } else { r.left() };
                    paint_bold(p, egui::pos2(x, y(&g)), g, size, tint.ink);
                }
                if let Some(g) = words {
                    let x = if right { r.left() + said } else { r.left() + bold + gap };
                    p.galley(egui::pos2(x, y(&g)), g, tint.quiet);
                }
            })
            .paint(ctx, key, crate::gui::layers::Layer::Tooltip, Place::At(of.at, of.pivot))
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

/// The name just given to this control (`Hint::called`), for its hint's first line.
fn name_of(resp: &Response) -> Option<String> {
    let pass = resp.ctx.cumulative_pass_nr();
    resp.ctx.data(|d| d.get_temp::<(Id, u64, String)>(Id::unique(CALLED_ID))).filter(|(id, said, _)| *id == resp.id && *said == pass).map(|(_, _, name)| name)
}

/// Put words on a response as its hover hint, unless hints are off; the control's name over them
/// in bold when it was `called` (and alone when hints are off).
pub(crate) fn show_words(resp: Response, words: &str) -> Response {
    let words = if shown(&resp.ctx) { words } else { "" };
    show_card(resp, words)
}

/// [`show_words`] whatever the hint mode: for words the hint modes do not hide (`Button::tooltip`).
pub(crate) fn show_card(resp: Response, words: &str) -> Response {
    let name = name_of(&resp);
    #[cfg(test)]
    audit::note(&resp, name.as_deref(), words);
    let Some(name) = name else {
        if words.is_empty() {
            return resp;
        }
        let resp = resp.on_hover_text(words).on_disabled_hover_text(words);
        show_on_focus(&resp, words);
        return resp;
    };
    if !words.is_empty() && resp.ctx.has_accesskit_node(resp.id) {
        // What egui does with `on_hover_text`'s words: the control's description, said after its name.
        resp.ctx.accesskit_node_builder(resp.id, |node| node.set_description(words));
    }
    let card = |ui: &mut Ui| {
        ui.set_max_width(ui.spacing().tooltip_width);
        bold_line(ui, &name);
        if !words.is_empty() {
            ui.label(words);
        }
    };
    let resp = resp.on_hover_ui(card).on_disabled_hover_ui(card);
    if opens_on_focus(&resp) {
        resp.show_tooltip_ui(card);
    }
    resp
}

/// How far to the right bold words are painted a second time, as a share of their size.
const BOLD: f32 = 0.045;

/// Paint `galley` in bold with its top left corner at `at`. No font in the app has a bold face, and
/// none of the 203 that draw the world's other writing systems comes with one, so it is drawn twice,
/// the second a hair to the right, as a browser makes a missing bold: every script gets one.
pub(crate) fn paint_bold(p: &egui::Painter, at: egui::Pos2, galley: std::sync::Arc<egui::Galley>, size: f32, ink: egui::Color32) {
    p.galley(at, galley.clone(), ink);
    p.galley(at + egui::vec2((size * BOLD).max(1.0 / p.ctx().pixels_per_point()), 0.0), galley, ink);
}

/// A line of bold words in a hint, in the style's strong ink.
fn bold_line(ui: &mut Ui, words: &str) {
    let size = egui::TextStyle::Body.resolve(ui.style()).size;
    let ink = ui.visuals().strong_text_color();
    // The room the second painting takes, between the letters.
    let text = egui::RichText::new(words).color(ink).extra_letter_spacing(size * BOLD * 0.5);
    let (at, galley, _) = egui::Label::new(text).selectable(false).layout_in_ui(ui);
    paint_bold(ui.painter(), at, galley, size, ink);
}

/// The hint of a control the KEYBOARD has reached (WCAG 1.4.13 and 2.1.1; the
/// accessibility audit, docs/design/wcag-audit-2026-10-23.md): a person who moves
/// with Tab gets the same plain words a mouse user gets by resting the pointer.
/// egui gives a button, a box or a slider focus only through the keyboard (a click
/// does not focus it), so focus means Tab. Not on a text box, so nothing sits under
/// the line someone is typing (a text box keeps an edit state; egui's own
/// `wants_keyboard_input` is true for ANY focused widget, so it cannot tell them apart).
pub(crate) fn show_on_focus(resp: &Response, words: &str) {
    if !words.is_empty() && opens_on_focus(resp) {
        resp.show_tooltip_text(words);
    }
}

/// Whether a control's hint opens because the keyboard is on it.
fn opens_on_focus(resp: &Response) -> bool {
    resp.has_focus() && !resp.hovered() && egui::widgets::text_edit::TextEditState::load(&resp.ctx, resp.id).is_none()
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

/// What a test sees of every hint on a page, not only the one under the pointer
/// (`widgets/hint_tests.rs`): each hinted control of the pass, and the name it was given.
#[cfg(test)]
pub(crate) mod audit {
    use super::*;

    const ON_ID: &str = "hos_hint_audit_on";
    const SEEN_ID: &str = "hos_hint_audit_seen";

    #[derive(Clone, Debug)]
    pub struct Hinted {
        pub id: Id,
        pub name: Option<String>,
        pub words: String,
    }

    pub fn start(ctx: &egui::Context) {
        ctx.data_mut(|d| d.insert_temp(Id::unique(ON_ID), true));
    }

    pub fn on(ctx: &egui::Context) -> bool {
        ctx.data(|d| d.get_temp(Id::unique(ON_ID))).unwrap_or(false)
    }

    pub fn note(resp: &Response, name: Option<&str>, words: &str) {
        if on(&resp.ctx) {
            let seen = Hinted { id: resp.id, name: name.map(str::to_string), words: words.to_string() };
            resp.ctx.data_mut(|d| d.get_temp_mut_or_default::<Vec<Hinted>>(Id::unique(SEEN_ID)).push(seen));
        }
    }

    /// Where the hints up now stand: egui's own, and the one line ([`line`]).
    pub fn up(ctx: &egui::Context) -> Vec<egui::Rect> {
        let mut at: Vec<egui::Rect> = ctx.memory(|m| m.areas().visible_layer_ids().into_iter().filter(|l| l.order == egui::Order::Tooltip).filter_map(|l| m.area_rect(l.id)).collect());
        at.extend(super::super::painted_card::rect(ctx, Id::unique(LINE_ID)));
        at
    }

    /// The hinted controls drawn since the last call.
    pub fn take(ctx: &egui::Context) -> Vec<Hinted> {
        ctx.data_mut(|d| std::mem::take(d.get_temp_mut_or_default::<Vec<Hinted>>(Id::unique(SEEN_ID))))
    }
}

#[cfg(test)]
#[path = "hint_tests.rs"]
mod name_tests;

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
