//! THE FOUR CORNERS (docs/design/navigation-redesign.md 13.5 to 13.8; rung 1, 2026-12-14): the
//! operator's Life, System, Play and Society, each in a corner of a computer's window in its own
//! colour, from his words of 2026-12-12: "The white area is what changes. The spots at the corners
//! would stay consistent for what they're for. Instead of squares we could have the buttons at right
//! angles at the corners icon in the very corner".
//!
//! `[◤ Life] [Back][Forward] [= Menu] H · Parent · Page ............ [System ◥]`
//! `                         (the page)                                       `
//! `[◣ Play] ...................................................... [bell][Society ◢]`
//!
//! - **A choice of the top bar** (prefs.rs `TopBar::Corners`, a computer's only): the one-row bar
//!   (bar.rs) runs between the top two corners, and a bar along the bottom holds the bottom two, the
//!   notices bell just inside Society's (13.1: the bell beside chat). The bottom bar's middle is kept
//!   free: in the world it will hold the game's hotkeys (13.1). Nothing is drawn in the world or on
//!   the title screen yet (rungs 4 and 6).
//! - **A corner opens its realm's table of contents**: the Menu page holding that realm alone, its
//!   groups and their pages A to Z in the language shown ([`sorted`]). The Menu button still opens
//!   every page, grouped by realm while the corners are chosen (mod.rs).
//! - **The realm you are in** ([`Menu::realm_of`] the page on screen, or the realm the Menu shows) has
//!   its corner in full colour with its word strong and underlined, and its colour is the line under
//!   the top bar ([`bar_line`]); the other corners are their colour dimmed toward the bar's. Colour is
//!   never the only sign: the word, the underline and the screen reader's "selected" say it too.
//! - **Two ways to set the word** (the file's `realms.label_style`, question 1 of 13.9): `level`, the
//!   icon in the very corner of a triangle the bar's height and the word beside its slope inside the
//!   bar, so nothing covers the page; or `diagonal`, the operator's drawing, the word at 45 degrees on
//!   a triangle of the theme's `realm_corner_size`, which reaches over the corner of the page. Its
//!   click area is the triangle itself (steps inside it, [`steps`]), so the page beside the slope keeps
//!   its clicks.
//!
//! WHAT IS DATA: the realms, their words, icons, colour tokens, corners and groups are
//! `data/gui/navigation.json` (`realms`, navigation.rs reads it once and on save); the colours are the
//! theme's `realm_life`, `realm_system`, `realm_play`, `realm_society`, the sizes the theme's
//! `nav_primary_height` (the bars and the level triangle), `nav_icon_size` and `realm_corner_size`. A
//! corner's icon and its slanted word take the light or dark text colour, whichever stands out more
//! against the fill ([`ink_on`]).
//!
//! COST (13.8's budget, under 0.1 ms a frame): one bottom panel and four Areas, each one filled
//! triangle, one icon of a few strokes and one word whose layout egui keeps between frames, on frames
//! the app draws anyway. Nothing animates and nothing asks for a repaint, so an idle app stays idle;
//! no file is read per frame. corners_tests.rs measures it headless and holds the idle frame to no
//! repaint request.

use egui::{Align2, Color32, FontId, Frame, Id, Pos2, Rect, Sense, Shape, Stroke, Vec2};
use humanity_core::i18n::{t_dyn, tf};

use super::prefs;
use crate::gui::layers::{self, Layer};
use crate::gui::navigation::{self, Corner, LabelStyle, Menu, NavButton, NavRealm};
use crate::gui::pages::escape_menu as em;
use crate::gui::theme::Theme;
use crate::gui::widgets::hint::Hint;
use crate::gui::{GuiPage, GuiState, How};

/// The bottom bar's egui id.
const BOTTOM_ID: &str = "nav_corners_bottom";
/// Between the triangle's slope and the word beside it (level).
const WORD_GAP: f32 = 6.0;
/// After the word, toward the bar's middle (level).
const PAD: f32 = 12.0;
/// Between a slanted word and the triangle's slope (diagonal).
const SLOPE_GAP: f32 = 4.0;
/// How many strips a slanted corner's triangle is cut into; all but the tip's take its clicks
/// ([`steps`], diagonal).
const STEPS: usize = 6;
/// How far an unlit corner's colour is dimmed toward the bar's (0: none, 1: the bar's own).
const DIM: f32 = 0.45;
/// Between the bell and Society's corner.
const BELL_GAP: f32 = 6.0;

/// Whether the corners show: a computer whose top bar is the four corners (prefs.rs).
pub fn on(state: &GuiState) -> bool {
    prefs::corners_on(state.nav.top_bar, humanity_core::platform::device::phone())
}

/// The side of a corner's triangle: the bar's height (level), or the theme's `realm_corner_size`
/// and never less than the bar (diagonal).
pub fn side(ctx: &egui::Context, theme: &Theme, style: LabelStyle) -> f32 {
    let bar = em::primary_height(ctx, theme);
    match style {
        LabelStyle::Level => bar,
        LabelStyle::Diagonal => theme.realm_corner_size.max(bar),
    }
}

/// The words' font: the body size, as the bar's own words.
fn font(theme: &Theme) -> FontId {
    FontId::proportional(theme.font_size_body)
}

/// The window corner a realm stands in, as a point.
fn corner_point(screen: Rect, c: Corner) -> Pos2 {
    Pos2::new(if c.left() { screen.left() } else { screen.right() }, if c.top() { screen.top() } else { screen.bottom() })
}

/// The directions from a corner into the window: +1 or -1 on each axis.
fn inward(c: Corner) -> Vec2 {
    Vec2::new(if c.left() { 1.0 } else { -1.0 }, if c.top() { 1.0 } else { -1.0 })
}

/// A corner's triangle: the corner itself, then the ends of its two sides.
pub fn triangle(screen: Rect, c: Corner, side: f32) -> [Pos2; 3] {
    let p = corner_point(screen, c);
    let d = inward(c);
    [p, p + Vec2::new(d.x * side, 0.0), p + Vec2::new(0.0, d.y * side)]
}

/// Where a corner's word starts from the corner (level): beside the slope at the bar's middle, clear
/// of it by [`WORD_GAP`] at the word's top and bottom.
fn word_offset(side: f32, word_h: f32) -> f32 {
    side * 0.5 + word_h * 0.5 + WORD_GAP
}

/// What a corner's layout needs to know of its word: its width and height in the words' font.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WordSize {
    pub w: f32,
    pub h: f32,
}

/// The word's size, measured with the context's fonts (egui keeps the layout between frames).
fn word_size(ctx: &egui::Context, theme: &Theme, words: &str) -> WordSize {
    let g = ctx.fonts_mut(|f| f.layout_no_wrap(words.to_string(), font(theme), Color32::PLACEHOLDER));
    WordSize { w: g.size().x, h: g.size().y }
}

/// The rect a corner takes in the window, a pure function of the window, the corner, the style, the
/// triangle's side and the word: the triangle and the word beside it, the bar's height (level), or
/// the triangle's square (diagonal). Its click area (level), and the room the bars keep free.
pub fn cell(screen: Rect, c: Corner, style: LabelStyle, side: f32, word: WordSize) -> Rect {
    let p = corner_point(screen, c);
    let d = inward(c);
    let size = match style {
        LabelStyle::Level => Vec2::new(word_offset(side, word.h) + word.w + PAD, side),
        LabelStyle::Diagonal => Vec2::splat(side),
    };
    Rect::from_two_pos(p, p + Vec2::new(d.x * size.x, d.y * size.y))
}

/// The click areas of a slanted corner: strips that stair-step inside its triangle, so the page beside
/// the slope keeps its own clicks. The first is the corner's keyboard stop.
///
/// The triangle is cut into [`STEPS`] strips from its horizontal side, each as wide as the triangle is
/// at the strip's far edge, so no strip reaches past the slope. The last strip's far edge is the
/// triangle's tip, no width at all, so it is left out (red without that, corners_tests.rs: kept half a
/// strip wide, it poked past the slope). The rest cover (STEPS - 1) / STEPS of the triangle: 5/6.
pub fn steps(screen: Rect, c: Corner, side: f32) -> Vec<Rect> {
    let p = corner_point(screen, c);
    let d = inward(c);
    let h = side / STEPS as f32;
    (0..STEPS - 1)
        .map(|k| {
            let near = k as f32 * h;
            let width = side - (k + 1) as f32 * h;
            Rect::from_two_pos(p + Vec2::new(0.0, d.y * near), p + Vec2::new(d.x * width, d.y * (near + h)))
        })
        .collect()
}

/// Each realm's cell this frame, in the file's order.
fn cells(ctx: &egui::Context, theme: &Theme, menu: &Menu) -> Vec<Rect> {
    let screen = ctx.content_rect();
    let style = menu.file.realms.label_style;
    let s = side(ctx, theme, style);
    menu.realms.iter().map(|r| cell(screen, r.corner, style, s, word_size(ctx, theme, t_dyn(&r.label)))).collect()
}

/// How far the top bar's contents keep from the window's left and right edges: the widths of the
/// top two corners' cells (none where a corner holds no realm).
pub fn top_insets(ctx: &egui::Context, theme: &Theme, menu: &Menu) -> (f32, f32) {
    let mut out = (0.0, 0.0);
    for (r, c) in menu.realms.iter().zip(cells(ctx, theme, menu)) {
        match r.corner {
            Corner::TopLeft => out.0 = c.width(),
            Corner::TopRight => out.1 = c.width(),
            _ => {}
        }
    }
    out
}

/// The bottom bar's height: the top bar's.
pub fn bottom_height(ctx: &egui::Context, theme: &Theme) -> f32 {
    em::primary_height(ctx, theme)
}

/// Where the notices bell stands while the corners show: in the bottom bar, just inside Society's
/// corner (the bottom-right one), centred in the bar, the size of the top bar's corner buttons.
pub fn bell_rect(ctx: &egui::Context, theme: &Theme) -> Rect {
    let menu = navigation::menu();
    let screen = ctx.content_rect();
    let size = em::corner_size(ctx, theme);
    let room = menu
        .realms
        .iter()
        .zip(cells(ctx, theme, &menu))
        .find(|(r, _)| r.corner == Corner::BottomRight)
        .map_or(0.0, |(_, c)| c.width());
    let bar = bottom_height(ctx, theme);
    let right = screen.right() - room - BELL_GAP;
    Rect::from_min_size(Pos2::new(right - size, screen.bottom() - bar + (bar - size) * 0.5), Vec2::splat(size))
}

/// The realm lit this frame: the one the Menu shows, on the Menu page; else the page on screen's.
pub fn lit(menu: &Menu, state: &GuiState) -> Option<usize> {
    if state.active_page == GuiPage::Menu {
        return state.nav.realm.as_deref().and_then(|id| menu.realm_index(id));
    }
    menu.realm_of(state.active_page, &state.active_dev_section)
}

/// A realm's colour, from its token.
pub fn colour(theme: &Theme, r: &NavRealm) -> Color32 {
    navigation::realm_colour_of(&r.colour).map_or(theme.text_muted(), |c| c(theme))
}

/// Open a realm's table of contents: the Menu page holding that realm alone. Over the page on screen
/// (a step From it, so Back returns there), or in place when the Menu is already open.
pub fn open_realm(state: &mut GuiState, id: &str) {
    state.nav.realm = Some(id.to_string());
    if state.active_page != GuiPage::Menu {
        state.go(GuiPage::Menu, How::From);
    }
}

/// A realm's groups with their pages, both A to Z in the language shown (ui-system.md principle 7:
/// "Sort in the language being shown, not by key"), as the words and the buttons.
pub fn sorted(r: &NavRealm) -> Vec<(&'static str, Vec<&NavButton>)> {
    let key = |s: &str| s.to_lowercase();
    let mut groups: Vec<(&'static str, Vec<&NavButton>)> = r
        .groups
        .iter()
        .map(|g| {
            let mut items: Vec<&NavButton> = g.items.iter().collect();
            items.sort_by_cached_key(|b| key(t_dyn(&b.label)));
            (t_dyn(&g.label), items)
        })
        .collect();
    groups.sort_by_cached_key(|(words, _)| key(words));
    groups
}

/// The light or dark text colour, whichever stands out more against `fill` (WCAG's contrast ratio).
pub fn ink_on(fill: Color32, light: Color32, dark: Color32) -> Color32 {
    let ratio = |a: f32, b: f32| (a.max(b) + 0.05) / (a.min(b) + 0.05);
    let f = luminance(fill);
    if ratio(luminance(light), f) >= ratio(luminance(dark), f) {
        light
    } else {
        dark
    }
}

/// A colour's relative luminance (WCAG 2.x), from its sRGB.
fn luminance(c: Color32) -> f32 {
    let lin = |v: u8| egui::ecolor::linear_f32_from_gamma_u8(v);
    0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b())
}

/// Draw the corners for this frame: the bottom bar, then the four corners over both bars. The top bar
/// is bar.rs's, kept clear of the top two ([`top_insets`]); the bell is gui/notice_panel.rs's, at
/// [`bell_rect`]. escape_menu.rs `draw_nav_bar` calls it when [`on`].
pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let menu = navigation::menu();
    bottom_bar(ctx, theme);
    let lit = lit(&menu, state);
    let rows = em::rows_height(ctx, theme);
    let mut chosen: Option<String> = None;
    for (i, (r, cell)) in menu.realms.iter().zip(cells(ctx, theme, &menu)).enumerate() {
        if corner(ctx, theme, &menu, r, cell, lit == Some(i), rows) {
            chosen = Some(r.id.clone());
        }
    }
    if let Some(id) = chosen {
        open_realm(state, &id);
    }
}

/// The bar along the bottom: room for the bottom two corners and the bell, its middle free. Added
/// before the warning strip (gui/bottom_strip.rs), so egui stacks it outermost, at the window's edge.
fn bottom_bar(ctx: &egui::Context, theme: &Theme) {
    let h = bottom_height(ctx, theme);
    // Windows anchored to the screen's bottom (dialogs, toasts, the chat videos' dock, the first
    // minutes' card) stand on `bottom_strip::height`: the bar counts in it, so they stand on it too.
    crate::gui::bottom_strip::add_height(ctx, h);
    ctx.root_ui(|root| {
        egui::Panel::bottom(BOTTOM_ID)
            .exact_size(h)
            .frame(Frame::NONE.fill(theme.bg_card()))
            .show_separator_line(false)
            .show(root, |ui| {
                let r = ui.max_rect();
                ui.painter().hline(r.x_range(), r.top(), Stroke::new(theme.border_width, theme.border()));
            })
    });
}

/// The line under the top bar while the corners show: the lit realm's colour, else (a page in no
/// realm) the top menu's own line.
pub fn bar_line(ctx: &egui::Context, theme: &Theme, state: &GuiState) {
    let menu = navigation::menu();
    let Some(r) = lit(&menu, state).and_then(|i| menu.realms.get(i)) else {
        em::rgb_separator(ctx, theme, "nav_corners_bar_sep", state.attack_pulse_active);
        return;
    };
    let c = colour(theme, r);
    ctx.root_ui(|root| {
        egui::Panel::top("nav_corners_bar_sep")
            .frame(Frame::NONE.fill(c).inner_margin(0.0))
            .exact_size(theme.nav_separator_height)
            .show_separator_line(false)
            .show(root, |_| {})
    });
}

/// One corner: its triangle, icon and word, its click area, its hint and its screen-reader name.
/// True when clicked.
fn corner(ctx: &egui::Context, theme: &Theme, menu: &Menu, r: &NavRealm, cell: Rect, lit: bool, rows: f32) -> bool {
    let style = menu.file.realms.label_style;
    let screen = ctx.content_rect();
    let s = side(ctx, theme, style);
    let words = t_dyn(&r.label);
    let area = layers::area(ctx, Id::unique(("nav_corner", r.id.as_str())), Layer::Primary)
        .fixed_pos(cell.min)
        // The Area's own response senses hover only (an Area's default, a click, would be a nameless
        // Tab stop of its own, as the bell's was: escape_menu's a11y walk).
        .sense(Sense::hover())
        .show(ctx, |ui| {
            ui.set_min_size(cell.size());
            let parts: Vec<Rect> = match style {
                LabelStyle::Level => vec![cell],
                LabelStyle::Diagonal => steps(screen, r.corner, s),
            };
            let id = |k: usize| Id::unique(("nav_corner_part", r.id.as_str(), k));
            // The first part is the corner's one keyboard stop, named; the rest only take the pointer.
            let stop = ui.interact(parts[0], id(0), Sense::click());
            let stop = em::named(stop, true, Some(lit), words);
            let stop = if r.corner.top() { stop.hint_dyn_below(rows, &r.hint) } else { stop.hint_dyn(&r.hint) };
            let (mut hovered, mut clicked, focused) = (stop.hovered(), stop.clicked(), stop.has_focus());
            for (k, part) in parts.iter().enumerate().skip(1) {
                let resp = ui.interact(*part, id(k), Sense::CLICK);
                let resp = if r.corner.top() { resp.hint_dyn_below(rows, &r.hint) } else { resp.hint_dyn(&r.hint) };
                hovered |= resp.hovered();
                clicked |= resp.clicked();
            }
            paint(ui.painter(), theme, r, screen, style, s, cell, lit, hovered || focused, focused);
            clicked
        });
    area.inner
}

/// Paint one corner. `strong`: lit, hovered or holding the keyboard (full colour); `focused` adds the
/// keyboard ring round the triangle.
#[allow(clippy::too_many_arguments)]
fn paint(p: &egui::Painter, theme: &Theme, r: &NavRealm, screen: Rect, style: LabelStyle, s: f32, cell: Rect, lit: bool, hover: bool, focused: bool) {
    let full = colour(theme, r);
    let fill = if lit || hover { full } else { full.lerp_to_gamma(theme.bg_card(), DIM) };
    let tri = triangle(screen, r.corner, s);
    if hover && style == LabelStyle::Level {
        p.rect_filled(cell, 0.0, theme.bg_tertiary());
    }
    p.add(Shape::convex_polygon(tri.to_vec(), fill, Stroke::NONE));
    if focused {
        p.add(Shape::closed_line(tri.to_vec(), Stroke::new(2.0, theme.border_focus())));
    }
    let ink = ink_on(fill, theme.text_strong(), theme.text_on_accent());
    let d = inward(r.corner);
    let corner = tri[0];
    // The icon in the very corner, well inside the slope.
    let icon = match style {
        LabelStyle::Level => theme.nav_icon_size.min(s * 0.4),
        LabelStyle::Diagonal => (theme.nav_icon_size * 1.2).min(s * 0.25),
    };
    let off = s * 0.07;
    let near = corner + Vec2::new(d.x * off, d.y * off);
    let ir = Rect::from_two_pos(near, near + Vec2::new(d.x * icon, d.y * icon));
    if let Some(paint_icon) = crate::gui::widgets::icons::named(&r.icon) {
        paint_icon(p, ir, ink);
    }
    let words = t_dyn(&r.label);
    match style {
        LabelStyle::Level => {
            let colour = if lit || hover { theme.text_strong() } else { theme.text_secondary() };
            let g = p.layout_no_wrap(words.to_string(), font(theme), colour);
            let x_off = word_offset(s, g.size().y);
            let cy = corner.y + d.y * s * 0.5;
            let x = if r.corner.left() { corner.x + x_off } else { corner.x - x_off - g.size().x };
            let at = Pos2::new(x, cy - g.size().y * 0.5);
            let size = g.size();
            p.galley(at, g, colour);
            if lit {
                // The realm you are in, said without colour too: its word underlined.
                p.hline(at.x..=at.x + size.x, at.y + size.y + 1.0, Stroke::new(2.0, full));
            }
        }
        LabelStyle::Diagonal => {
            let g = p.layout_no_wrap(words.to_string(), font(theme), ink);
            // Along the slope, its far edge SLOPE_GAP inside it: the centre's distance from the
            // corner along the diagonal is the slope's (s / sqrt 2) less half the word's height.
            let along = s / std::f32::consts::SQRT_2 - g.size().y * 0.5 - SLOPE_GAP;
            let centre = corner + d * (along / std::f32::consts::SQRT_2);
            // Read from the lower end of the slope to the upper: up and right on the top-left and
            // bottom-right corners, down and right on the other two.
            let angle = if r.corner.top() == r.corner.left() { -std::f32::consts::FRAC_PI_4 } else { std::f32::consts::FRAC_PI_4 };
            let pos = centre - g.size() * 0.5;
            let shape = egui::epaint::TextShape::new(pos, g, ink).with_angle_and_anchor(angle, Align2::CENTER_CENTER);
            p.add(shape);
            if lit {
                // The realm you are in, said without colour too: an edge along its slope.
                p.line_segment([tri[1], tri[2]], Stroke::new(3.0, theme.text_strong()));
            }
        }
    }
}

/// The words a screen reader and the Menu use for the realm view's note line.
pub fn view_note(r: &NavRealm) -> String {
    tf("realm.view_note", &[("realm", &t_dyn(&r.label))])
}

#[cfg(test)]
#[path = "corners_tests.rs"]
mod tests;
