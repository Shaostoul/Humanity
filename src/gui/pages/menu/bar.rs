//! The one-row top bar (docs/design/navigation-redesign.md sections 2 and 3, rung 3, 2026-11-30),
//! from the operator's words on his phone: "We'll have like the hamburger icon followed by the text
//! "menu" ... then we can do the breadcrumb after with the H icon, parent page, sub page ... Then top
//! right we'll have a notification bell icon". (Since 2026-12-18 the bell is the chat button, which
//! opens the chat; the notices are a place in the chat's list: gui/chat_box.rs.)
//!
//! `[Back][Forward]  [= Menu]  H · Parent · Page ......................... [Chat]`
//!
//! - **Back and Forward** at the far left, the same buttons as the two rows' (escape_menu.rs).
//! - **The Menu button**: the three-line icon and the word Menu (as "How buttons show" says: icon and
//!   word, icon only or word only, its screen-reader name the same in all three), a finger tall on
//!   a phone. It opens the Menu page (pages/menu/mod.rs), every page in one list.
//! - **The breadcrumb** ([`super::crumbs`]): the H (Home) and the parent page as buttons, the page on
//!   screen as words that are not a button (named "..., current page" for screen readers), the
//!   chosen separator between them, decorative and never a Tab stop. When it does not fit, the parent
//!   becomes a "..." button that opens the Menu (whose header shows the whole path), then the "..."
//!   goes too, then the page's name is cut with an ellipsis; the H always stays.
//! - **The chat button** is gui/chat_box.rs's, at the window's right edge (no help button with this
//!   bar: help is the Menu's Help chapter). The bar keeps its corner free.
//! - **With the four corners** (corners.rs, docs/design/navigation-redesign.md 13.8 rung 1) the bar
//!   runs between the top two corners (the chat button is in the bottom bar then) and holds Back and
//!   Forward alone, each [`ARROW_WIDE`] times as wide as it is tall: no Menu button and no path (13.19,
//!   the operator, 2026-12-18: "the life menu is still showing redundant buttons"; his screen showed
//!   Life's house and word, the Menu button and the path's H and Menu, each saying a thing twice).
//!   Life's corner says which realm you are in and opens its page, the page names itself, and the
//!   Menu's Help and How buttons show close System's table of contents (More, at the end of System's
//!   buttons). Since 2026-12-21 (13.22) every page of the top two realms is a button in their sections
//!   (corners.rs, realm_buttons.rs), so the bar is as many rows tall as the taller of the two; Back and
//!   Forward stand after Life's buttons, in the middle of Life's section's height. The clock stands
//!   just after Forward (on the band outside Life's slanted end, clock.rs, 13.14), the WIP badge
//!   before System's section.
//!
//! Tab order: Back, Forward, Menu, the breadcrumb's buttons, the chat button (a11y_tests.rs walks it);
//! with the corners Life's corner, Back, Forward, the clock (corners_tests.rs
//! `tab_reads_the_bars_left_to_right`).
//! Sizes are theme tokens: the row is `nav_primary_height`, a finger (the theme's `touch_target`)
//! on a phone, and every button in it at least a finger wide there. COST: one row of at most six
//! pieces laid out on frames the app draws anyway; the menu file is read once (navigation.rs).

use egui::{Color32, CornerRadius, FontId, Frame, Id, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};
use humanity_core::i18n::{t, t_dyn, tf};

use super::crumbs::{self, Crumb, Role};
use crate::gui::pages::escape_menu as em;
use crate::gui::theme::Theme;
use crate::gui::widgets::hint::Hint;
use crate::gui::{GuiState, NavDisplayMode};

/// The Menu button's egui id (the Menu page gives the keyboard back to it on closing).
pub(crate) const MENU_BUTTON_ID: &str = "nav_menu_button";
/// The space between pieces of the row.
const GAP: f32 = 5.0;
/// The space inside the Menu button around its icon and word.
const PAD: f32 = 10.0;
/// The space inside a breadcrumb button around its words.
const CRUMB_PAD: f32 = 6.0;
/// The space either side of a separator.
const SEP_PAD: f32 = 4.0;
/// Between an icon and its word.
const ICON_GAP: f32 = 6.0;
/// The room kept between the breadcrumb and the chat button.
const BUTTON_ROOM: f32 = 8.0;
/// With the corners, how many times its height Back and Forward are wide, standing alone in Life's
/// section (13.19; the website's shell.js says the same).
pub(crate) const ARROW_WIDE: f32 = 1.5;
/// Between Back and Forward.
const BETWEEN_ARROWS: f32 = 3.0;

/// With the corners, the width Back and Forward take in Life's section after its buttons: a gap,
/// both, and the gap before its slanted end ([`draw`]; corners.rs `layout` keeps it free).
pub(crate) fn arrows_width(ctx: &egui::Context, theme: &Theme) -> f32 {
    GAP + 2.0 * em::primary_button_height(ctx, theme) * ARROW_WIDE + BETWEEN_ARROWS + GAP
}

/// Draw the bar (escape_menu.rs `draw_nav_bar` calls it when [`em::menu_bar`] says so). With the
/// corners, returns where the top-left corner's section ends, just after Forward: the page's tint
/// runs round it (corners.rs `draw`).
pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) -> Option<f32> {
    let menu = crate::gui::navigation::menu();
    let corners = super::corners::on(state);
    // The room kept at the left with the corners: the top-left corner's cell (at the right, the
    // top-right corner's section and its WIP badge: corners::top_right_start).
    let left_room = if corners { super::corners::top_insets(ctx, theme, &menu).0 } else { 0.0 };
    // With the corners the bar is the page's own colour but for the top two corners' sections, which
    // corners.rs paints here (13.11): no line runs across it.
    let fill = if corners { theme.bg_primary() } else { theme.bg_card() };
    let mut top_left_end = None;
    ctx.root_ui(|root| egui::Panel::top("nav_menu_bar")
        // With the corners, as many rows as the taller of the top two sections (corners.rs `layout`).
        .exact_size(if corners { super::corners::top_height(ctx, theme) } else { em::primary_height(ctx, theme) })
        .frame(Frame::NONE.fill(fill).inner_margin(egui::Margin::symmetric(8, 0)))
        // The RGB line under the bar is the divider (the sections' edges with the corners); the
        // panel's own grey line would double it.
        .show_separator_line(false)
        .show(root, |ui| {
            let full = ui.max_rect();
            let screen = ctx.content_rect();
            // The sections' fills go under everything the bar draws: their place is kept now, their
            // shapes set once the breadcrumb's end is known. The painter reaches the window's edges,
            // past the bar's margins.
            let p = ui.painter().with_clip_rect(Rect::from_x_y_ranges(screen.x_range(), full.y_range()));
            let under = corners.then(|| p.add(egui::Shape::Noop));
            let bh = em::primary_button_height(ctx, theme);
            // With the corners, in the middle of Life's section, however many rows it is.
            let middle = if corners { screen.top() + super::corners::section_height(ctx, theme, &menu, crate::gui::navigation::Corner::TopLeft) / 2.0 } else { full.center().y };
            let top = middle - bh / 2.0;
            let mut x = if left_room > 0.0 { (screen.left() + left_room + GAP).max(full.left()) } else { full.left() };
            // With the corners Back and Forward stand alone in Life's section, wider (13.19).
            let w = if corners { bh * ARROW_WIDE } else { bh };
            for back in [true, false] {
                let r = Rect::from_min_size(egui::pos2(x, top), Vec2::new(w, bh));
                em::arrow_button(ui, theme, state, r, back);
                x = r.right() + BETWEEN_ARROWS;
            }
            let end = if corners {
                // Life's section ends just after Forward.
                x - BETWEEN_ARROWS
            } else {
                x += GAP;
                let r = menu_button(ui, theme, state, egui::pos2(x, top), bh);
                x = r.right() + GAP + SEP_PAD;
                let path = crumbs::crumbs(&menu, state.shell.active_page, &state.shell.active_dev_section);
                let sep = super::prefs::separator_text(&menu, &state.shell.nav.separator).to_string();
                let right = full.right() - em::corner_size(ctx, theme) - BUTTON_ROOM;
                breadcrumb(ui, theme, state, &path, &sep, x, right.max(x), top, bh)
            };
            if let Some(under) = under {
                // The top-left section ends just after Forward (the operator, 2026-12-14: "end after
                // \"Notes\" and curve up in a 45 degree angle", the path's last word until 13.19).
                top_left_end = Some(end + GAP);
                let painted = super::corners::paint_sections(ctx, theme, &p, under, true, end + GAP);
                for (corner, section) in painted {
                    match corner {
                        // The clock on the band outside Life's slanted end, just after the breadcrumb.
                        crate::gui::navigation::Corner::TopLeft if super::clock::fits(ctx, theme, &menu, end + GAP) => {
                            super::clock::draw(ui, theme, state, &super::clock::band(ctx, theme, &section));
                        }
                        // The WIP badge on the band outside System's slanted end.
                        crate::gui::navigation::Corner::TopRight if super::wip_badge::shown() => {
                            super::wip_badge::draw(ui, theme, state, &super::wip_badge::band(ctx, theme, &section));
                        }
                        _ => {}
                    }
                }
            }
        }));
    if !corners {
        // On a phone showing the realms, in the colour of the realm lit (13.21).
        em::separator(ctx, theme, "nav_menu_bar_sep", state.acting.attack_pulse_active, super::corners::line(theme, state));
    }
    top_left_end
}

/// The Menu button at `at`, `bh` tall. Returns its rect.
fn menu_button(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, at: Pos2, bh: f32) -> Rect {
    let mode = state.shell.nav.display;
    let size = theme.font_size_body;
    let words = t("nav.menu");
    let icon = theme.nav_icon_size;
    let w = match mode {
        NavDisplayMode::IconOnly => bh,
        NavDisplayMode::TextOnly => PAD + text_w(ui, words, size) + PAD,
        NavDisplayMode::Both => PAD + icon + ICON_GAP + text_w(ui, words, size) + PAD,
    }
    .max(em::least_width(ui.ctx()));
    let r = Rect::from_min_size(at, Vec2::new(w, bh));
    let id = Id::unique(MENU_BUTTON_ID);
    let resp = em::named(ui.interact(r, id, Sense::click()), true, None, t("nav.menu_name"));
    if super::take_return_focus(ui.ctx()) {
        resp.request_focus();
    }
    let fill = if resp.hovered() { theme.hover_over(theme.bg_secondary()) } else { theme.bg_secondary() };
    let p = ui.painter();
    p.rect_filled(r, CornerRadius::same(6), fill);
    // The border: the accent (rung 4 gives it the shared, quantised colour cycle); the hover
    // outline under the pointer.
    let edge = if resp.hovered() { theme.hover_stroke() } else { Stroke::new(theme.nav_active_border_width, theme.accent()) };
    p.rect_stroke(r, CornerRadius::same(6), edge, StrokeKind::Inside);
    let ink = theme.text_strong();
    let mut cx = r.left() + PAD;
    if mode.show_icon() {
        let ir = if mode.show_label() {
            Rect::from_min_size(egui::pos2(cx, r.center().y - icon / 2.0), Vec2::splat(icon))
        } else {
            Rect::from_center_size(r.center(), Vec2::splat(icon))
        };
        paint_lines(p, ir, ink);
        cx += icon + ICON_GAP;
    }
    if mode.show_label() {
        let g = p.layout_no_wrap(words.to_string(), FontId::proportional(size), ink);
        p.galley(egui::pos2(cx, r.center().y - g.size().y / 2.0), g, ink);
    }
    let rows = em::rows_height(ui.ctx(), theme);
    let resp = if mode.show_label() { resp } else { resp.called(words) };
    let resp = resp.hint_below(rows, "nav.menu_hint");
    if resp.clicked() {
        // Opened from the keyboard (no pointer click this frame): the Menu takes the keyboard to its
        // first row, and gives it back to this button when it closes (section 3, Focus).
        let keyboard = !ui.input(|i| i.pointer.any_click());
        super::open(ui.ctx(), state, keyboard);
    }
    r
}

/// The three lines of the Menu button's icon, painted (no font glyph needed).
pub(crate) fn paint_lines(p: &egui::Painter, r: Rect, ink: Color32) {
    let w = r.width().min(r.height());
    let stroke = Stroke::new((w * 0.12).max(1.5), ink);
    let c = r.center();
    for k in [-1.0_f32, 0.0, 1.0] {
        let y = c.y + k * w * 0.3;
        p.line_segment([egui::pos2(c.x - w * 0.42, y), egui::pos2(c.x + w * 0.42, y)], stroke);
    }
}

fn text_w(ui: &egui::Ui, words: &str, size: f32) -> f32 {
    ui.painter().layout_no_wrap(words.to_string(), FontId::proportional(size), Color32::PLACEHOLDER).size().x
}

/// What a breadcrumb level shows: its icon (when "How buttons show" shows icons and the page has a
/// picture on the desktop) and its words (when words show, or when it has no picture: a level is
/// never blank). The H is its icon alone wherever icons show (the operator: "the H icon, parent page,
/// sub page"), its word Home only when words alone show; its screen-reader name is Home either way.
fn shows(mode: NavDisplayMode, c: &Crumb) -> (bool, bool) {
    let has_icon = crate::gui::widgets::icons::named(&c.button.icon).is_some();
    let icon = mode.show_icon() && has_icon;
    if c.role == Role::Home && icon {
        return (true, false);
    }
    (icon, mode.show_label() || !icon)
}

/// A level's words: the H's are "Home"; every other level's are its page's name.
fn crumb_words(c: &Crumb) -> &'static str {
    if c.role == Role::Home {
        t("nav.breadcrumb_home")
    } else {
        t_dyn(&c.button.label)
    }
}

/// A level's natural width, without a button's least width.
fn crumb_w(ui: &egui::Ui, theme: &Theme, mode: NavDisplayMode, c: &Crumb, bh: f32) -> f32 {
    let (icon, words) = shows(mode, c);
    if icon && !words {
        return bh;
    }
    let i = if icon { theme.nav_icon_size + ICON_GAP } else { 0.0 };
    CRUMB_PAD + i + text_w(ui, crumb_words(c), theme.font_size_body) + CRUMB_PAD
}

/// Each level's width as the breadcrumb lays it out: its natural width, a button's least width for
/// every level but the page on screen (which is not a button).
fn level_widths(ui: &egui::Ui, theme: &Theme, mode: NavDisplayMode, path: &[Crumb], bh: f32) -> Vec<f32> {
    let least = em::least_width(ui.ctx());
    let last = path.len().saturating_sub(1);
    path.iter()
        .enumerate()
        .map(|(i, c)| {
            let w = crumb_w(ui, theme, mode, c, bh);
            // A button is at least a finger wide on a phone; the page on screen is not a button.
            if i == last { w } else { w.max(least) }
        })
        .collect()
}

/// A separator's width between two levels.
fn sep_width(ui: &egui::Ui, theme: &Theme, sep: &str) -> f32 {
    text_w(ui, sep, theme.font_size_body) + 2.0 * SEP_PAD
}

/// The pieces the breadcrumb draws, in order, with their widths, after fitting (module docs).
#[derive(Debug, Clone, PartialEq)]
enum Piece {
    Level(usize, f32),
    Ellipsis(f32),
    Sep(f32),
}

/// Fit the levels' widths into `room`: all of them; else the parent as an ellipsis button of
/// `ell_w`; else without the parent at all; then the last level's width cut to what is left (never below zero). The first level
/// (the H) always stays. A pure function of the numbers, tested on its own (menu_tests.rs).
fn fit(widths: &[f32], parent: Option<usize>, sep_w: f32, ell_w: f32, room: f32) -> Vec<Piece> {
    let mut pieces: Vec<Piece> = Vec::new();
    for (i, w) in widths.iter().enumerate() {
        if i > 0 {
            pieces.push(Piece::Sep(sep_w));
        }
        pieces.push(Piece::Level(i, *w));
    }
    let total = |ps: &[Piece]| ps.iter().map(|p| match p {
        Piece::Level(_, w) | Piece::Ellipsis(w) | Piece::Sep(w) => *w,
    }).sum::<f32>();
    if total(&pieces) <= room {
        return pieces;
    }
    if let Some(pi) = parent {
        if let Some(slot) = pieces.iter_mut().find(|p| matches!(p, Piece::Level(i, _) if *i == pi)) {
            *slot = Piece::Ellipsis(ell_w);
        }
        // Still too long: the "..." goes too (with its separator) before the page's own name is cut,
        // which the operator's phone needs (412 points: "H · ... · N..." told nothing; the Menu button
        // beside it opens the whole path anyway).
        if total(&pieces) > room {
            if let Some(at) = pieces.iter().position(|p| matches!(p, Piece::Ellipsis(_))) {
                pieces.drain(at - 1..=at);
            }
        }
    }
    let over = total(&pieces) - room;
    if over > 0.0 {
        if let Some(Piece::Level(i, w)) = pieces.last().cloned() {
            if i > 0 {
                *pieces.last_mut().expect("a last piece") = Piece::Level(i, (w - over).max(0.0));
            }
        }
    }
    pieces
}

/// Draw the breadcrumb from `x0` to at most `right`, buttons `bh` tall at `top`. Returns where it
/// ends: the right edge of its last piece (`x0` when the path is empty).
#[allow(clippy::too_many_arguments)]
fn breadcrumb(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, path: &[Crumb], sep: &str, x0: f32, right: f32, top: f32, bh: f32) -> f32 {
    if path.is_empty() {
        return x0;
    }
    let mode = state.shell.nav.display;
    let least = em::least_width(ui.ctx());
    let last = path.len() - 1;
    let widths = level_widths(ui, theme, mode, path, bh);
    let parent = path.iter().position(|c| c.role == Role::Parent);
    let sep_w = sep_width(ui, theme, sep);
    let ell_w = (CRUMB_PAD + text_w(ui, "\u{2026}", theme.font_size_body) + CRUMB_PAD).max(least).max(bh * 0.75);
    let pieces = fit(&widths, parent, sep_w, ell_w, right - x0);
    let rows = em::rows_height(ui.ctx(), theme);
    let full_path = crumbs::path_words(path, sep);
    let mut x = x0;
    for piece in pieces {
        match piece {
            Piece::Sep(w) => {
                // Decorative: painted, never a widget, so it is no Tab stop and no screen reader
                // reads it (section 3: the path is a list in order).
                let r = Rect::from_min_size(egui::pos2(x, top), Vec2::new(w, bh));
                let p = ui.painter();
                p.text(r.center(), egui::Align2::CENTER_CENTER, sep, FontId::proportional(theme.font_size_body), theme.text_muted());
                x += w;
            }
            Piece::Ellipsis(w) => {
                let r = Rect::from_min_size(egui::pos2(x, top), Vec2::new(w, bh));
                let resp = em::named(ui.interact(r, Id::unique("nav_crumb_more"), Sense::click()), true, None, t("nav.breadcrumb_more"));
                paint_button(ui, theme, r, resp.hovered());
                ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, "\u{2026}", FontId::proportional(theme.font_size_body), theme.text_primary());
                if resp.called(t("nav.breadcrumb_more")).hint_below(rows, "nav.breadcrumb_more_hint").clicked() {
                    super::open(ui.ctx(), state, false);
                }
                x += w;
            }
            Piece::Level(i, w) => {
                let c = &path[i];
                let r = Rect::from_min_size(egui::pos2(x, top), Vec2::new(w, bh));
                if i == last {
                    // The page on screen: words that are not a button, named for screen readers as
                    // the current page, the whole path with it (section 2, item 6).
                    let name = tf("nav.breadcrumb_current", &[("page", &crumb_words(c)), ("path", &full_path)]);
                    let resp = ui.interact(r, Id::unique("nav_crumb_current"), Sense::hover());
                    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &name));
                    paint_level(ui, theme, mode, c, r, theme.text_strong(), w < widths[i]);
                } else {
                    let (id, words, hint) = match c.role {
                        Role::Home => ("nav_crumb_home", t("nav.breadcrumb_home"), "nav.breadcrumb_home_hint"),
                        _ => ("nav_crumb_parent", t_dyn(&c.button.label), "nav.breadcrumb_parent_hint"),
                    };
                    let resp = em::named(ui.interact(r, Id::unique(id), Sense::click()), true, None, words);
                    paint_button(ui, theme, r, resp.hovered());
                    paint_level(ui, theme, mode, c, r, theme.text_primary(), false);
                    let resp = if shows(mode, c).1 { resp } else { resp.called(words) };
                    if resp.hint_below(rows, hint).clicked() {
                        em::open(state, &c.button);
                    }
                }
                x += w;
            }
        }
    }
    x
}

/// A breadcrumb button's face: the rows' quiet fill; under the pointer, the hover tokens' fill over
/// it and their outline round it.
fn paint_button(ui: &egui::Ui, theme: &Theme, r: Rect, hovered: bool) {
    let fill = if hovered { theme.hover_over(theme.bg_secondary()) } else { theme.bg_secondary() };
    ui.painter().rect_filled(r, CornerRadius::same(6), fill);
    if hovered {
        ui.painter().rect_stroke(r, CornerRadius::same(6), theme.hover_stroke(), StrokeKind::Inside);
    }
}

/// A level's icon and words in `r`; `cut` when its words do not all fit (they end in an ellipsis).
fn paint_level(ui: &egui::Ui, theme: &Theme, mode: NavDisplayMode, c: &Crumb, r: Rect, ink: Color32, cut: bool) {
    let (icon, words) = shows(mode, c);
    let p = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
    let s = theme.nav_icon_size;
    if icon && !words {
        if let Some(paint) = crate::gui::widgets::icons::named(&c.button.icon) {
            paint(&p, Rect::from_center_size(r.center(), Vec2::splat(s)), ink);
        }
        return;
    }
    let mut x = r.left() + CRUMB_PAD;
    if icon {
        if let Some(paint) = crate::gui::widgets::icons::named(&c.button.icon) {
            paint(&p, Rect::from_min_size(egui::pos2(x, r.center().y - s / 2.0), Vec2::splat(s)), ink);
        }
        x += s + ICON_GAP;
    }
    let room = (r.right() - CRUMB_PAD - x).max(0.0);
    let mut job = egui::text::LayoutJob::simple_singleline(crumb_words(c).to_string(), FontId::proportional(theme.font_size_body), ink);
    if cut {
        job.wrap = egui::text::TextWrapping { max_width: room, max_rows: 1, break_anywhere: true, overflow_character: Some('\u{2026}') };
    }
    let g = ui.fonts_mut(|f| f.layout_job(job));
    p.galley(egui::pos2(x, r.center().y - g.size().y / 2.0), g, ink);
}

#[cfg(test)]
pub(super) fn fit_for_test(widths: &[f32], parent: Option<usize>, sep_w: f32, ell_w: f32, room: f32) -> Vec<(char, f32)> {
    fit(widths, parent, sep_w, ell_w, room)
        .into_iter()
        .map(|p| match p {
            Piece::Level(_, w) => ('L', w),
            Piece::Ellipsis(w) => ('E', w),
            Piece::Sep(w) => ('S', w),
        })
        .collect()
}
