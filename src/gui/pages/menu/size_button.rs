//! THE SIZE OF EVERYTHING IN THE TOP BAR (docs/design/navigation-redesign.md 13.32, 2026-12-25). The
//! operator, 2026-12-25: "Let's add the UI scale button to the right of the language button at the to
//! right to the left of wip."; "We can just show a percentage number"; "Can we angle the percentage like
//! WIP?"; and of the drawing with this panel, "That works, what you showed".
//!
//! - **The button shows the size itself**, "150%", between the language and the WIP badge (corners.rs
//!   `TopRightBands`), and stands beside the language in the other bars too (word_button.rs).
//! - **A press opens a small panel**: smaller, the size, larger, and a few sizes to press, each shown at its
//!   own size. It is the SAME setting as Settings > Look and language (gui/font_size.rs), taken at once, saved as any
//!   setting is.
//! - **Nothing in the panel moves while it is open.** Changing the size changes how many pixels a point is,
//!   which would pull the panel out from under the pointer; so its places are worked out once, in pixels,
//!   as it opens ([`Place`]), and drawn there at that scale until it closes. Opened again it has the new size.
//! - **There is always a way back from too large**: the panel is laid out inside the window it opens in, made
//!   smaller as a whole where the window is low ([`Place::fit`]), and Escape or a press outside closes it.
//! - **By keyboard**: a Tab stop between the language and the WIP badge; Enter opens the panel, Tab goes along
//!   smaller, larger and the sizes, Enter presses one, Escape gives the button the keyboard back.
//!
//! WHAT IS DATA: the sizes it offers (`sizes.offered` in data/gui/navigation.json), its words
//! (`size_button.*`, `settings.font_size`), its yellow (the theme's `warning`, half a step down).
//!
//! COST: word_button.rs's; the panel is one of egui's popups and a dozen shapes while it is open.

use egui::{Color32, CornerRadius, FontId, Id, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Vec2};
use humanity_core::i18n::{labelled, t};

use super::word_button::{self, At};
use super::corners;
use crate::gui::font_size;
use crate::gui::pages::escape_menu as em;
use crate::gui::theme::{Theme, LINE};
use crate::gui::widgets::hint::Hint;
use crate::gui::widgets::touch;
use crate::gui::GuiState;

/// The button, by egui id.
pub(crate) const BUTTON_ID: &str = "nav_size";
/// Its panel, by egui id; smaller, larger and each size in it, by [`part_id`].
pub(crate) const PANEL_ID: &str = "nav_size_panel";
/// Where [`Place`] is kept while the panel is open.
const PLACE_ID: &str = "nav_size_place";
/// The panel's width, inside its edge, between its parts, and between it and the bar or the window's edge.
const WIDTH: f32 = 264.0;
const PAD: f32 = 12.0;
const GAP: f32 = 6.0;
const EDGE: f32 = 4.0;
/// The point at the panel's top, under the button.
const POINT: f32 = 7.0;
/// Smaller's and larger's height, and their width.
const STEP: Vec2 = Vec2::new(44.0, 36.0);
/// A line of words is this many times its font's size tall.
const LEAD: f32 = 1.35;

/// Its width in a bar: the same for every size, so nothing beside it moves.
pub fn width(ctx: &egui::Context, theme: &Theme) -> f32 {
    word_button::width(ctx, theme, &[&font_size::written(font_size::MAX_PERCENT)])
}

/// What it is called: "Size of everything: 150%".
pub(crate) fn name(percent: f32) -> String {
    labelled(t("settings.font_size"), font_size::written(percent))
}

/// A control in the panel by what it does: "smaller", "larger", or a size ("125%").
pub(crate) fn part_id(what: &str) -> Id {
    Id::unique((PANEL_ID, what))
}

/// Where everything in the panel stands, in the window's pixels, as it was when the panel opened.
#[derive(Clone, PartialEq, Debug)]
struct Place {
    /// The window it was worked out for, in pixels.
    window: Vec2,
    /// How much smaller than everything else it is drawn, for a low window (1: no smaller).
    by: f32,
    /// A point of the theme's sizes in pixels, here.
    scale: f32,
    all: Rect,
    title: Rect,
    smaller: Rect,
    number: Rect,
    larger: Rect,
    sizes: Vec<Rect>,
    line: Rect,
}

impl Place {
    /// Under the button at `button`, whose bar ends at `foot`, between `left` and `right`, with room for `n`
    /// sizes; as large as the app is drawn now, or as much smaller as the window's height asks.
    fn new(ctx: &egui::Context, theme: &Theme, button: Rect, foot: f32, (left, right): (f32, f32), n: usize) -> Self {
        let whole = Self::fit(ctx, theme, button, foot, (left, right), n, 1.0);
        let window = ctx.content_rect();
        let most = window.height() - 2.0 * EDGE;
        let tall = whole.all.height() / ctx.pixels_per_point();
        if tall <= most { whole } else { Self::fit(ctx, theme, button, foot, (left, right), n, most / tall) }
    }

    fn fit(ctx: &egui::Context, theme: &Theme, button: Rect, foot: f32, (left, right): (f32, f32), n: usize, by: f32) -> Self {
        let window = ctx.content_rect();
        let w = (WIDTH * by).min(right - left);
        let inner = w - 2.0 * PAD * by;
        let lines = |words: &str, size: f32| ctx.fonts_mut(|f| f.layout(words.to_string(), FontId::proportional(size * by), Color32::PLACEHOLDER, inner)).rows.len() as f32 * size * by * LEAD;
        // A finger's size on a phone, on the glass: larger words do not make it larger.
        let least = touch::target(ctx).unwrap_or(0.0) / ctx.zoom_factor();
        let (title, line) = (lines(t("settings.font_size"), theme.font_size_body), lines(t("size_button.at_once"), theme.font_size_small));
        let step = Vec2::new((STEP.x * by).max(least), (STEP.y * by).max(least));
        // A size's button: the largest shown at its own size, its number under it.
        let sample = (theme.font_size_body * font_size::MAX_PERCENT / 100.0 / ctx.zoom_factor() * by + theme.font_size_small * by) * LEAD;
        let sample = (sample + GAP * by).max(least);
        let tall = 2.0 * PAD * by + title + step.y + sample + line + 3.0 * GAP * by;
        let x = (button.center().x - w * 0.5).min(right - w).max(left);
        let y = (foot + EDGE + POINT * by).min(window.bottom() - EDGE - tall).max(window.top() + EDGE);
        let all = Rect::from_min_size(Pos2::new(x, y), Vec2::new(w, tall));
        let mut at = all.min + Vec2::splat(PAD * by);
        let mut row = |h: f32| {
            let r = Rect::from_min_size(at, Vec2::new(inner, h));
            at.y += h + GAP * by;
            r
        };
        let (title, steps, samples, line) = (row(title), row(step.y), row(sample), row(line));
        let each = (inner - (n as f32 - 1.0) * GAP * by) / n as f32;
        let ppp = ctx.pixels_per_point();
        let px = |r: Rect| Rect::from_min_max((r.min.to_vec2() * ppp).to_pos2(), (r.max.to_vec2() * ppp).to_pos2());
        Place {
            window: window.size() * ppp,
            by,
            scale: ppp * by,
            all: px(all),
            title: px(title),
            smaller: px(Rect::from_min_size(steps.min, step)),
            number: px(steps.shrink2(Vec2::new(step.x, 0.0))),
            larger: px(Rect::from_min_size(Pos2::new(steps.right() - step.x, steps.top()), step)),
            sizes: (0..n).map(|k| px(Rect::from_min_size(Pos2::new(samples.left() + k as f32 * (each + GAP * by), samples.top()), Vec2::new(each, sample)))).collect(),
            line: px(line),
        }
    }
}

/// Draw the button in `rect` and its panel while it is open.
pub(crate) fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, rect: Rect, at: At) {
    let ctx = ui.ctx().clone();
    let panel = Id::unique(PANEL_ID);
    let was_open = egui::Popup::is_id_open(&ctx, panel);
    let percent = font_size::checked(state.prefs.settings.font_size);
    let resp = word_button::draw(ui, theme, BUTTON_ID, rect, at, &font_size::written(percent), &name(percent), "size_button.hint", was_open, "search");
    let menu = crate::gui::navigation::menu();
    let offered = &menu.file.sizes.offered;
    let kept = Id::unique(PLACE_ID);
    let window = ctx.content_rect();
    // Kept as it opened, unless the window itself changed.
    let place = ctx.data(|d| d.get_temp::<Place>(kept)).filter(|p| was_open && (p.window - window.size() * ctx.pixels_per_point()).length() < 2.0);
    let place = place.unwrap_or_else(|| {
        let sides = match at {
            At::Bar(_) => (window.left(), window.right()),
            At::Band(..) => corners::between_columns(&ctx, theme),
        };
        Place::new(&ctx, theme, rect, at.foot(rect), (sides.0 + EDGE, sides.1 - EDGE), offered.len())
    });
    let here = place.all.min.to_vec2() / ctx.pixels_per_point();
    let point = (at.foot(rect), rect.center().x);
    let pressed = egui::Popup::from_toggle_button_response(&resp)
        .id(panel)
        .at_position(here.to_pos2())
        .align(egui::RectAlign::BOTTOM_START)
        .align_alternatives(&[])
        .gap(0.0)
        .frame(egui::Frame::NONE)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .accessible_name(t("settings.font_size"))
        .show(|ui| contents(ui, theme, &place, point, percent, offered))
        .and_then(|r| r.inner);
    ctx.data_mut(|d| d.insert_temp(kept, place));
    if let Some(next) = pressed.map(font_size::checked).filter(|n| (n - percent).abs() > f32::EPSILON) {
        state.prefs.settings.font_size = next;
        state.prefs.settings_dirty = true;
        ctx.request_repaint();
    }
    // Closed from the keyboard: the button takes it back.
    let closed = was_open && !egui::Popup::is_id_open(&ctx, panel);
    if closed && !ctx.input(|i| i.pointer.any_click()) {
        resp.request_focus();
    }
}

/// The panel at its `place`, its point at the button (`point`: its bar's foot, its middle). The size
/// pressed, if one was.
fn contents(ui: &mut egui::Ui, theme: &Theme, place: &Place, point: (f32, f32), percent: f32, offered: &[f32]) -> Option<f32> {
    let ctx = ui.ctx().clone();
    let ppp = ctx.pixels_per_point();
    let pt = |r: Rect| Rect::from_min_max((r.min.to_vec2() / ppp).to_pos2(), (r.max.to_vec2() / ppp).to_pos2());
    // The theme's `n` points as they were when it opened.
    let of = |n: f32| n * place.scale / ppp;
    let font = |n: f32| FontId::proportional(of(n));
    let all = pt(place.all);
    ui.allocate_exact_size(all.size(), Sense::hover());
    let p = ui.painter().with_clip_rect(ctx.content_rect());
    let (ground, edge) = (theme.bg_card(), Stroke::new(LINE.max(of(LINE)), theme.warning_steps().gold));
    let round = CornerRadius::same(of(theme.border_radius) as u8);
    p.rect(all, round, ground, edge, StrokeKind::Inside);
    // Its point, while the bar still ends above it: a size chosen here may have made the bar taller.
    if point.0 <= all.top() - of(POINT) + 0.5 {
        let x = point.1.clamp(all.left() + of(PAD), all.right() - of(PAD));
        let (tip, half) = (Pos2::new(x, all.top() - of(POINT)), of(POINT));
        let (a, b) = (Pos2::new(x - half, all.top() + edge.width), Pos2::new(x + half, all.top() + edge.width));
        p.add(egui::Shape::convex_polygon(vec![tip, b, a], ground, Stroke::NONE));
        p.line_segment([a, tip], edge);
        p.line_segment([tip, b], edge);
    }
    let words = |r: Rect, key: &'static str, size: f32, ink: Color32| {
        let g = p.layout(t(key).to_string(), font(size), ink, r.width() + 1.0);
        p.galley(r.min, g, ink);
    };
    words(pt(place.title), "settings.font_size", theme.font_size_body, theme.text_strong());
    let written = p.layout_no_wrap(font_size::written(percent), font(theme.font_size_heading), theme.text_strong());
    p.galley(pt(place.number).center() - written.size() * 0.5, written, theme.text_strong());
    words(pt(place.line), "size_button.at_once", theme.font_size_small, theme.text_secondary());

    // What each control does stands under the panel, over none of it.
    let hint_at = Pos2::new(all.right(), all.bottom() + EDGE);
    let mut pressed = None;
    for (what, at, key, hint, next) in [
        ("smaller", place.smaller, "size_button.smaller", "size_button.smaller_hint", font_size::smaller(percent)),
        ("larger", place.larger, "size_button.larger", "size_button.larger_hint", font_size::larger(percent)),
    ] {
        let r = pt(at);
        let can = (next - percent).abs() > f32::EPSILON;
        // Still a stop of the keyboard's at the end of the way, so a hand on it does not lose its place.
        let resp = em::named(ui.interact(r, part_id(what), Sense::click()), can, None, t(key)).called(t(key)).hint_at(hint_at, egui::Align2::RIGHT_TOP, hint);
        let (fill, ink) = if what == "larger" { (theme.accent(), theme.text_on_accent()) } else { (theme.bg_tertiary(), theme.text_primary()) };
        let (fill, ink) = if can { (fill, ink) } else { (theme.bg_tertiary(), theme.text_muted()) };
        p.rect_filled(r, round, fill);
        ring(&p, theme, &resp, r, round, fill, can);
        let (c, arm, stroke) = (r.center(), of(6.0), Stroke::new(of(2.0), ink));
        p.line_segment([c - Vec2::new(arm, 0.0), c + Vec2::new(arm, 0.0)], stroke);
        if what == "larger" {
            p.line_segment([c - Vec2::new(0.0, arm), c + Vec2::new(0.0, arm)], stroke);
        }
        if resp.clicked() && can {
            pressed = Some(next);
        }
    }
    for (&size, at) in offered.iter().zip(&place.sizes) {
        let (r, named, on) = (pt(*at), font_size::written(size), (size - percent).abs() < 0.5);
        let resp = ui.interact(r, part_id(&named), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, on, &named));
        let resp = resp.called(&named).hint_at(hint_at, egui::Align2::RIGHT_TOP, "size_button.size_hint");
        let fill = if on { em::tint(theme.accent(), 60) } else { theme.bg_secondary() };
        let line = if on { Stroke::new(of(2.0), theme.accent()) } else { Stroke::new(LINE, theme.border()) };
        p.rect(r, round, fill, line, StrokeKind::Inside);
        ring(&p, theme, &resp, r, round, theme.bg_secondary(), true);
        let small = of(theme.font_size_small);
        p.text(Pos2::new(r.center().x, r.bottom() - of(GAP) * 0.5), egui::Align2::CENTER_BOTTOM, &named, FontId::proportional(small), theme.text_secondary());
        // At its own size on the glass, whatever size everything has now, but never past its button.
        let own = theme.font_size_body * size / 100.0 / ctx.zoom_factor() * place.by;
        let above = Pos2::new(r.center().x, r.bottom() - of(GAP) * 0.5 - small * LEAD);
        p.text(above, egui::Align2::CENTER_BOTTOM, t("size_button.sample"), FontId::proportional(own.min(r.width() * 0.7)), theme.text_strong());
        if resp.clicked() {
            pressed = Some(size);
        }
    }
    pressed
}

/// The keyboard's ring or the pointer's outline round a control at `r` on `ground`.
fn ring(p: &egui::Painter, theme: &Theme, resp: &Response, r: Rect, round: CornerRadius, ground: Color32, can: bool) {
    if resp.has_focus() {
        p.rect_stroke(r, round, theme.focus_stroke_on(ground), StrokeKind::Inside);
    } else if resp.hovered() && can {
        p.rect_stroke(r, round, theme.hover_stroke_on(ground), StrokeKind::Inside);
    }
}

#[cfg(test)]
#[path = "size_button_tests.rs"]
mod tests;
