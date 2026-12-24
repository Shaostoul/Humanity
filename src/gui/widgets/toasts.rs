//! The pop-up notices: a short line that says something happened ("Theme saved"), gone by itself.
//!
//! WITH THE FOUR CORNERS THEY COME OUT FROM UNDER THE BELL (docs/design/navigation-redesign.md 13.27,
//! 2026-12-23; the operator: "Oh, what if we have the notifications cascade off to the left of the WIP
//! button?"; the bell and the language button stand between it and them since the same evening, 13.28).
//! The newest slides out from under the bell along the top bar, each older one is pushed
//! further left, and as one goes the rest close up, so a notice covers nothing of the page. The bar's
//! empty middle is the room ([`room`], which pages/menu/bar.rs marks each frame). One that does not fit
//! on a line there (a long one, a narrow window) stands under the bar at the same end, wrapped.
//!
//! ELSEWHERE (the world, the title screen, the other menus, a phone) they stack upward from the bottom
//! middle, clear of the unfinished-software warning.
//!
//! A notice takes NO CLICK: it is painted, never an egui Area (BUG-316, 2026-11-15). egui gives every
//! Area a widget rect the size of what it holds, and its hit test stops at the topmost layer with one
//! under the pointer, so a pile of notices took the click of the first-run privacy window's button.
//!
//! COST: nothing while there is none; with some, one shape, one icon and one line of words each.

use egui::{Align2, Color32, CornerRadius, Pos2, Rect, Stroke, StrokeKind, Vec2};

use crate::gui::layers::{self, Layer};
use crate::gui::pages::menu::corners;
use crate::gui::theme::{translucent, Theme};
use crate::gui::widgets::icons::pictures;
use crate::gui::{GuiState, Toast, ToastKind};

/// The widest a notice's words run before they wrap, in points: about a hundred characters at the body
/// size. A narrower window wraps them sooner.
const WORDS_MAX: f32 = 760.0;
/// Inside a notice, beside its icon and its words.
const PAD: f32 = 14.0;
/// Inside a notice, above and below its words.
const PAD_Y: f32 = 9.0;
/// Between the icon and the words.
const ICON_GAP: f32 = 9.0;
/// The room a notice keeps from the window's sides.
const SIDE: f32 = 16.0;
/// Between two notices.
const GAP: f32 = 4.0;
/// How long a notice takes to fade at the end of its life, in seconds.
const FADE: f64 = 0.5;
/// How long one takes to slide out from the bell, and the rest to close up after one, in seconds.
const SLIDE: f64 = 0.22;
/// How far the lowest stands above the warning's strip at the bottom, in points.
const ABOVE_BOTTOM: f32 = 48.0;

const ROOM: &str = "hos_toast_room";
const RECTS: &str = "hos_toast_rects";

/// The top bar's empty middle on this frame, for the notices: from `left` to where the bell
/// meets the window's top edge, `height` tall. pages/menu/bar.rs says so as it draws
/// the bar with the four corners.
pub fn room(ctx: &egui::Context, bar: Rect) {
    let pass = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique(ROOM), (pass, bar)));
}

fn bar_room(ctx: &egui::Context) -> Option<Rect> {
    let pass = ctx.cumulative_pass_nr();
    ctx.data(|d| d.get_temp::<(u64, Rect)>(egui::Id::unique(ROOM))).filter(|(at, _)| *at == pass).map(|(_, r)| r)
}

/// Where this frame's notices were painted, oldest first: a painted one has no Area whose rect egui
/// keeps, so a test or a check that places things round them reads these.
pub fn toast_rects(ctx: &egui::Context) -> Vec<Rect> {
    ctx.data(|d| d.get_temp::<Vec<Rect>>(egui::Id::unique(RECTS))).unwrap_or_default()
}

/// The colour that says which kind it is, and the icon that says it without colour.
fn kind(theme: &Theme, kind: ToastKind) -> (Color32, &'static str) {
    match kind {
        ToastKind::Success => (theme.success(), "check"),
        ToastKind::Info => (theme.accent(), "info"),
        ToastKind::Error => (theme.danger(), "warning"),
    }
}

/// How far along its slide out a notice of this `age` is, 0 to 1, and back to 0 as it goes.
fn slid(age: f64, life: f64, still: bool) -> f32 {
    if still {
        return 1.0;
    }
    let t = (age / SLIDE).min((life - age) / SLIDE).clamp(0.0, 1.0) as f32;
    // Fast at first, then settling.
    1.0 - (1.0 - t).powi(3)
}

/// One notice laid out: its words (on one line, or wrapped), and the whole piece's size.
struct Laid {
    words: std::sync::Arc<egui::Galley>,
    icon: f32,
    size: Vec2,
}

fn lay(ctx: &egui::Context, theme: &Theme, toast: &Toast, wrap: f32) -> Laid {
    let font = egui::FontId::proportional(theme.font_size_body);
    let icon = theme.font_size_body * 1.25;
    let words = ctx.fonts_mut(|f| f.layout(toast.text.clone(), font, Color32::PLACEHOLDER, wrap));
    let size = Vec2::new(PAD + icon + ICON_GAP + words.size().x + PAD, words.size().y.max(icon) + 2.0 * PAD_Y);
    Laid { words, icon, size }
}

/// The notices of this frame, over everything (layer 1, gui/layers.rs).
pub fn draw_toasts(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let now = ctx.input(|i| i.time);
    // Those the engine queued get their time here, the first place the queue and egui's clock meet.
    for (text, kind) in state.shell.pending_toasts.drain(..).collect::<Vec<_>>() {
        state.toast(text, kind, now);
    }
    for text in state.shell.pending_notices.drain(..).collect::<Vec<_>>() {
        state.notice(text, now);
    }
    state.shell.toasts.retain(|t| now - t.created < t.life);
    let toasts = &state.shell.toasts;
    let mut rects = vec![Rect::NOTHING; toasts.len()];
    if !toasts.is_empty() {
        ctx.request_repaint(); // the fade and the slide move with no input
        match bar_room(ctx) {
            Some(bar) => beside_bell(ctx, theme, toasts, now, state.prefs.settings.reduce_motion, bar, &mut rects),
            None => from_the_bottom(ctx, theme, toasts, now, &mut rects),
        }
    }
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique(RECTS), rects));
}

/// How solid a notice is: whole until its last half second.
fn fade(toast: &Toast, now: f64) -> f32 {
    ((toast.life - (now - toast.created)) / FADE).clamp(0.0, 1.0) as f32
}

/// Along the top bar from the bell leftward, the newest first; one that does not fit on a line in
/// what is left of the bar stands under it, wrapped.
fn beside_bell(ctx: &egui::Context, theme: &Theme, toasts: &[Toast], now: f64, still: bool, bar: Rect, rects: &mut [Rect]) {
    let mut right = bar.right() - GAP;
    let page = crate::gui::bottom_strip::room_above(ctx);
    let mut under = bar.bottom() + 2.0 * GAP;
    for (i, toast) in toasts.iter().enumerate().rev() {
        let alpha = fade(toast, now);
        let out = slid(now - toast.created, toast.life, still);
        let line = lay(ctx, theme, toast, f32::INFINITY);
        // The words keep clear of the slants at both ends, which lean as far as the bar is tall.
        let wide = line.size.x + bar.height();
        let one_line = !toast.text.contains('\n') && line.words.size().y <= bar.height() - 2.0;
        if one_line && right - wide >= bar.left() {
            let left = right - wide * out;
            rects[i] = piece(ctx, theme, toast, &line, i, Rect::from_x_y_ranges(left..=right, bar.y_range()), alpha * out);
            right -= (wide + GAP) * out;
        } else {
            let wrapped = lay(ctx, theme, toast, (page.width() - 2.0 * SIDE - 2.0 * PAD - line.icon - ICON_GAP).clamp(120.0, WORDS_MAX));
            let at = Pos2::new(page.right() - SIDE - wrapped.size.x, under);
            rects[i] = boxed(ctx, theme, toast, &wrapped, i, Rect::from_min_size(at, wrapped.size), alpha);
            under += wrapped.size.y + GAP;
        }
    }
}

/// One in the bar: `shows` of it is out from under the bell (its span along the window's top edge), both
/// ends leaning as System's section does. Returns the box round it.
fn piece(ctx: &egui::Context, theme: &Theme, toast: &Toast, laid: &Laid, i: usize, shows: Rect, alpha: f32) -> Rect {
    let (edge, icon) = kind(theme, toast.kind);
    let fill = edge.lerp_to_gamma(theme.bg_primary(), 0.68);
    let ink = corners::ink_on(fill, theme.text_strong(), theme.text_on_accent());
    let a = |c: Color32| translucent(c, (f32::from(c.a()) * alpha) as u8);
    let lean = shows.height();
    let whole = Rect::from_x_y_ranges(shows.left()..=shows.right() + lean, shows.y_range());
    let p = layers::painter(ctx, egui::Id::unique(("hos_toast", i)), Layer::Tooltip);
    let line = crate::gui::theme::LINE;
    let (top, bottom) = (shows.top() + line / 2.0, shows.bottom() - line / 2.0);
    let shape = vec![
        Pos2::new(shows.left(), top),
        Pos2::new(shows.right(), top),
        Pos2::new(shows.right() + lean, bottom),
        Pos2::new(shows.left() + lean, bottom),
    ];
    p.add(egui::Shape::convex_polygon(shape, a(fill), Stroke::new(line, a(edge))));
    // From its left end, so the words come out from under the bell with it, clear of both slants.
    let start = shows.left() + lean + PAD;
    let p = p.with_clip_rect(Rect::from_x_y_ranges(shows.left()..=shows.right() + lean / 2.0, shows.y_range()));
    words(&p, laid, start, shows.center().y, icon, a(edge.lerp_to_gamma(ink, 0.25)), a(ink));
    whole
}

/// One in a box of its own.
fn boxed(ctx: &egui::Context, theme: &Theme, toast: &Toast, laid: &Laid, i: usize, r: Rect, alpha: f32) -> Rect {
    let (edge, icon) = kind(theme, toast.kind);
    let a = |c: Color32| translucent(c, (f32::from(c.a()) * alpha) as u8);
    let p = layers::painter(ctx, egui::Id::unique(("hos_toast", i)), Layer::Tooltip);
    p.rect(r, CornerRadius::same(theme.border_radius as u8), a(theme.bg_card()), Stroke::new(1.5_f32, a(edge)), StrokeKind::Inside);
    words(&p, laid, r.left() + PAD, r.center().y, icon, a(edge), a(theme.text_primary()));
    r
}

/// The icon and the words after it, from `x`, both centred on `y`.
fn words(p: &egui::Painter, laid: &Laid, x: f32, y: f32, icon: &str, edge: Color32, ink: Color32) {
    let square = Align2::LEFT_CENTER.anchor_size(Pos2::new(x, y), Vec2::splat(laid.icon));
    if !pictures::paint(p, square, edge, icon) {
        p.circle_filled(square.center(), 4.0, edge);
    }
    p.galley(Pos2::new(square.right() + ICON_GAP, y - laid.words.size().y / 2.0), laid.words.clone(), ink);
}

/// From the bottom middle up, the oldest lowest, each above the one below by its real height.
fn from_the_bottom(ctx: &egui::Context, theme: &Theme, toasts: &[Toast], now: f64, rects: &mut [Rect]) {
    let page = crate::gui::bottom_strip::room_above(ctx);
    // From the top of the unfinished-software warning, which egui's anchor does not know about.
    let mut bottom = page.bottom() - ABOVE_BOTTOM;
    for (i, toast) in toasts.iter().enumerate() {
        let wrap = (page.width() - 2.0 * SIDE - 2.0 * PAD - theme.font_size_body * 1.25 - ICON_GAP).clamp(120.0, WORDS_MAX);
        let laid = lay(ctx, theme, toast, wrap);
        let at = Pos2::new(page.center().x - laid.size.x / 2.0, bottom - laid.size.y);
        rects[i] = boxed(ctx, theme, toast, &laid, i, Rect::from_min_size(at, laid.size), fade(toast, now));
        bottom = at.y - GAP;
    }
}

#[cfg(test)]
#[path = "toasts_tests.rs"]
mod tests;
