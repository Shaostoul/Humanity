//! THE FOUR CORNERS (docs/design/navigation-redesign.md 13.5 to 13.8; rung 1, 2026-12-14): the
//! operator's Life, System, Play and Society, each in a corner of a computer's window in its own
//! colour, from his words of 2026-12-12: "The white area is what changes. The spots at the corners
//! would stay consistent for what they're for. Instead of squares we could have the buttons at right
//! angles at the corners icon in the very corner".
//!
//! `[◤ Life] /2026:12:22:14:03:09/ [Back][Forward] /Profile/Wallet/   \bell\EN\100%\WIP\ [System ◥]`
//! `[icons ]                    (the page)                      [icons  ]`
//! `[◣ Play] \door\                                             [Chat ◢]`
//!
//! - **A choice of the top bar** (prefs.rs `TopBar::Corners`, a computer's only): the one-row bar
//!   (bar.rs) runs between the top two corners, and a bar along the bottom holds the bottom two. The
//!   bottom right one is the chat button (13.38, 2026-12-24, the operator: "What if we make the only
//!   button on the bottom right the chat button?"): it opens the chat box, and Society's pages stand in
//!   the column from it, Humanity, which the corner opened before, among them. The bottom bar's middle is kept
//!   free: in the world it will hold the game's hotkeys (13.1). Nothing is drawn in the world or on
//!   the title screen yet (rungs 4 and 6).
//! - **A corner opens its realm's own page** (13.22, 2026-12-21, the operator: "Instead of clicking on
//!   life and going to a submenu, just go to the life page with its data and what not"): the file's
//!   `page` for the realm (Life's Profile, System's Settings, Game's own page;
//!   realm_buttons.rs `opens`). With the slanted words a corner opens its table of contents (the Menu
//!   page holding that realm alone, its groups and their pages A to Z in the language shown,
//!   [`sorted`]), or its one page. The Menu button still opens every page, grouped by realm while the
//!   corners are chosen (mod.rs).
//! - **Every page of the realm is an icon in a column from its corner** (13.25, 2026-12-22, the
//!   operator: "I'm not happy with the current menu. Let's change how it is. Same 4 corners. Icons go
//!   vertical from their corner icon with its label. Icons can be by themselves, mouse over shows
//!   horizontal text then description continue right. Easier on the eyes. The top remains the life
//!   button but, after that becomes the clock horizontally. Then extrapolate to all 4 corners."):
//!   down the window's side from the top corners, up it from the bottom ones ([`layout`],
//!   [`column_shape`]; realm_buttons.rs `column`), as tall as the window lets them be, then More for
//!   what does not fit, which opens the realm's table of contents. Each side of the window keeps a
//!   column's width for them, so the page stands between the two and nothing covers it ([`side_bars`]).
//!   The bars hold only each corner and what follows it: Life the clock, then Back and Forward and the
//!   tabs of the pages folded together with the one on screen (13.28, parts_strip.rs); System the WIP
//!   badge, the size, the language and the bell; Play the door.
//! - **Each corner holds its part of a bar, its section** ([`section`], 13.11, the operator's words of
//!   2026-12-14: "What if we got rid of the full line and instead added slanted end caps to the
//!   life/play/etc. sections"): its triangle and its word, edged in its realm's colour along the bar's
//!   inner side, then up (or down) to the window's edge at 45 degrees; its column goes on from it,
//!   edged the same down its inner side and ended at 45 degrees too. The bars between the sections are
//!   the page's own colour, with no line across them.
//! - **A band on a corner's slanted end** ([`sliver`]): the unfinished-software warning as a
//!   yellow WIP band on the top-right one (wip_badge.rs) instead of the strip along the bottom, and past
//!   it the size, the language and the bell, each on a darker yellow, the bell black with no new notice
//!   ([`TopRightBands`], 13.28 and 13.32); the date and time on a light pink band on the
//!   top-left one, just after its word (clock.rs, 13.14: "Let's do the clock on life"); and a
//!   door straight into the world on a light pear band on the bottom-left one (door.rs, 13.14: "I like
//!   the idea of the door for immediate entry on the sliver").
//! - **White words and icons on every corner** ([`ink`], 13.12: "Let's do white text on all text by
//!   default"), the realm colours dark enough to hold them; the two bands keep dark ink, which is what
//!   reads on yellow and light cyan.
//! - **The window takes the lit realm's colour at its edges** ([`vignette`], 13.12: "add a vignette
//!   to the interior window area of the color of the page"; 13.13: "that vignette should be into those
//!   black bar spots so the window looks fuller. The vignette should adjust to fit the corner widget
//!   shape/size"): a colour bleed from the window's edges and from the edges of every corner's
//!   section, column, band and triangle ([`frame_shapes`]), never over them, so it reaches into the bars
//!   between the sections and runs along each corner's border. The first of the designs 13.12 plans;
//!   its strength and depth are the theme's.
//! - **The realm you are in** ([`Menu::realm_of`] the page on screen, or the realm the Menu shows) has
//!   its corner in full colour with its word underlined and in the menu's channeling colour (the RGB
//!   cycle by default, [`lit_word`], 13.12); Every section's edge is its realm's full colour at the theme's active width, lit or not
//!   (13.13: "The corner widgets should all have active borders where the vignette runs along").
//!   Colour is never the only sign: the word, the underline and the screen reader's "selected" say
//!   it too.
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
//! `nav_primary_height` (the bars and the level triangle), `nav_icon_size` and `realm_corner_size`;
//! the page's tint `realm_area_alpha` and `realm_area_depth`.
//!
//! THREE SHADES (13.26, 2026-12-22, the operator: "That way it's not just black?"; theme/realm_shades.rs):
//! each corner's triangle is its colour's `_bright` shade, the slanted piece beside it (the clock, the
//! door, the chat button; the WIP badge keeps its warning yellow) the colour itself, its word and its
//! column the `_deep` one, lit or not. What is written on each is the theme's `realm_ink`, or black where
//! that cannot be read (`Theme::realm_ink_on`).
//!
//! COST (13.8's budget, under 0.1 ms a frame): the corners' layout worked out once a pass ([`layout`]:
//! four words measured, which egui keeps laid out between frames, and two dozen rects), three panels
//! and nine Areas, each corner one filled triangle, one icon of a few strokes and one word, each page
//! one icon, four sections of four points and four columns of five with an edge each, six bands, and
//! the tint (one mesh along the window's
//! edges, its cells half its depth across, the few beside a corner cut round it: about 400 points and
//! 500 triangles at the shipped depth on the TV), on frames the app draws anyway (a computer draws every frame, so the lit word's colour
//! cycle asks for none). Nothing animates and nothing asks for a repaint, so an idle app stays idle;
//! no file is read per frame. corners_tests.rs measures it headless and holds the idle frame to no
//! repaint request.

use std::sync::Arc;

use egui::{Align2, Color32, FontId, Frame, Id, Painter, Pos2, Rect, Sense, Shape, Stroke, Vec2};
use humanity_core::i18n::{t, t_dyn, tf};

use super::prefs;
use super::realm_buttons as rb;
use crate::gui::chat_box;
use crate::gui::layers::{self, Layer};
use crate::gui::navigation::{self, Corner, LabelStyle, Menu, NavButton, NavRealm};
use crate::gui::pages::escape_menu as em;
use crate::gui::theme::{RealmShades, Theme};
use crate::gui::widgets::chat_button::{self, Shown};
use crate::gui::widgets::hint::Hint;
use crate::gui::{GuiPage, GuiState, How};

/// The bottom bar's egui id, and the two side bars'.
const BOTTOM_ID: &str = "nav_corners_bottom";
const LEFT_ID: &str = "nav_corners_left";
const RIGHT_ID: &str = "nav_corners_right";
/// Between a side's two columns, kept where both have one.
const COLUMN_GAP: f32 = 8.0;
/// With the names chosen to show too, the most of the window's width the two side bars may take
/// between them; past it the icons stand alone.
const NAMES_SHARE: f32 = 0.4;
/// Between the triangle's slope and the word beside it (level).
const WORD_GAP: f32 = 6.0;
/// After the word, toward the bar's middle (level).
const PAD: f32 = 12.0;
/// Between a slanted word and the triangle's slope (diagonal).
const SLOPE_GAP: f32 = 4.0;
/// How many strips a slanted corner's triangle is cut into; all but the tip's take its clicks
/// ([`steps`], diagonal).
const STEPS: usize = 6;
/// Round a corner's round picture, which stands whole in the corner in place of its triangle (13.40): from it to the
/// window's two edges, to the bar's inner side and to the word.
const ROUND_ROOM: f32 = 4.0;
/// Inside a band, beside what stands on it.
const BAND_PAD: f32 = 4.0;
/// The vignette's paint-only layer, by egui id.
const VIGNETTE_ID: &str = "nav_realm_vignette";
/// Where [`note_drawn`] keeps the pass the bars were drawn in, for [`tint`].
const TINT_KEY: &str = "nav_realm_tint_drawn";
/// Where [`layout`] keeps this pass's layout, with what it was worked out for.
const LAYOUT_KEY: &str = "nav_corner_layout";
/// The tint's grid: its cells half its depth across, never smaller or larger than these (points).
const CELL_MIN: f32 = 12.0;
const CELL_MAX: f32 = 96.0;
/// A part of a cut cell smaller than this (square points) is a sliver along a shape's side, dropped.
const SLIVER: f32 = 0.01;

/// Whether the corners show: a computer whose top bar is the four corners (prefs.rs).
pub fn on(state: &GuiState) -> bool {
    prefs::corners_on(state.shell.nav.top_bar, humanity_core::platform::device::phone())
}

/// Whether the realms wear their colours: the corners chosen, on a computer or a phone (prefs.rs
/// `realms_on`, 13.21).
pub fn realms(state: &GuiState) -> bool {
    prefs::realms_on(state.shell.nav.top_bar)
}

/// A phone showing the corners partly (13.21): the one-row bar with the realms in their colours.
pub fn phone_realms(state: &GuiState) -> bool {
    realms(state) && humanity_core::platform::device::phone()
}

/// The line under a phone's bar (and under the Menu page's header) in the colour of the realm lit
/// (13.21), where the computer's corners have their sections' edges: None on a computer, with the
/// realms off, or on a page in no realm (the two rows' animated line then, escape_menu.rs
/// `rgb_separator`).
pub fn line(theme: &Theme, state: &GuiState) -> Option<Color32> {
    if !phone_realms(state) {
        return None;
    }
    let menu = navigation::menu();
    lit(&menu, state).and_then(|i| menu.realms.get(i)).map(|r| shades(theme, r).middle)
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
/// of it by [`WORD_GAP`] at the word's top and bottom; or beside its round picture ([`ROUND_ROOM`]).
fn word_offset(side: f32, word: WordSize) -> f32 {
    if word.round { side + ROUND_ROOM } else { side * 0.5 + word.h * 0.5 + WORD_GAP }
}

/// Whether the icon `name` is a round picture, which stands whole in a corner (`style`: with the words level).
fn is_round(name: &str, style: LabelStyle) -> bool {
    style == LabelStyle::Level && crate::gui::widgets::icons::named(name).is_some_and(|i| i.is_picture())
}

/// What a corner's layout needs to know of its word: its width and height in the words' font, and whether a round picture
/// stands before it ([`is_round`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WordSize {
    pub w: f32,
    pub h: f32,
    pub round: bool,
}

/// The word's size, measured with the context's fonts (egui keeps the layout between frames).
fn word_size(ctx: &egui::Context, theme: &Theme, words: &str, round: bool) -> WordSize {
    let g = ctx.fonts_mut(|f| f.layout_no_wrap(words.to_string(), font(theme), Color32::PLACEHOLDER));
    WordSize { w: g.size().x, h: g.size().y, round }
}

/// The rect a corner takes in the window, a pure function of the window, the corner, the style, the
/// triangle's side and the word: the triangle and the word beside it, the bar's height (level), or
/// the triangle's square (diagonal). Its click area (level), and the room the bars keep free.
pub fn cell(screen: Rect, c: Corner, style: LabelStyle, side: f32, word: WordSize) -> Rect {
    let p = corner_point(screen, c);
    let d = inward(c);
    let size = match style {
        LabelStyle::Level => Vec2::new(word_offset(side, word) + word.w + PAD, side),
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

/// Each bar's height: the one-row top bar's.
pub fn row_height(ctx: &egui::Context, theme: &Theme) -> f32 {
    em::primary_height(ctx, theme)
}

/// Where one realm's corner and its column stand this pass (13.25).
#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
    /// Its corner ([`own_cell`]): its triangle and word.
    pub own: Rect,
    /// Its pages' icons, from the corner on (realm_buttons.rs `Slot`), and where each stands.
    pub spots: Vec<(rb::Slot, Rect)>,
    /// The column they stand in, its slanted end included; None with nothing in it.
    pub column: Option<Rect>,
}

/// Every realm's [`Placed`] this pass, in the file's order, the two side bars' widths (0 for a side
/// with no column), how the columns' buttons show, and how long each column's slanted end is.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Layout {
    pub placed: Vec<Placed>,
    pub left: f32,
    pub right: f32,
    pub show: rb::Show,
    pub slant: f32,
}

/// The corners' layout this pass (13.25): each side's two columns share the window's height
/// (realm_buttons.rs `columns`). Worked out once a pass and kept for the pass's other callers (the
/// bars, the bands, the tint); a new pass, window, menu or size works it out again, so nothing is
/// reused across frames.
pub fn layout(ctx: &egui::Context, theme: &Theme, menu: &Menu) -> Arc<Layout> {
    type Key = (u64, usize, Rect, u32, crate::gui::NavDisplayMode);
    let screen = ctx.content_rect();
    let h = row_height(ctx, theme);
    let key: Key = (ctx.cumulative_pass_nr(), menu as *const Menu as usize, screen, h.to_bits(), rb::display(ctx));
    if let Some((k, l)) = ctx.data(|d| d.get_temp::<(Key, Arc<Layout>)>(Id::unique(LAYOUT_KEY))) {
        if k == key {
            return l;
        }
    }
    let l = Arc::new(work_out(ctx, theme, menu, screen, h));
    ctx.data_mut(|d| d.insert_temp(Id::unique(LAYOUT_KEY), (key, l.clone())));
    l
}

/// [`layout`], worked out: the buttons' height both sides share, so their icons stand level; how many
/// pages each column shows; and each side bar's width, the bars' height for the icons alone. With each name under its
/// icon chosen (13.36) every page shows and the slanted ends give way first (realm_buttons.rs `named`); where the window
/// is too low for that, all four go back to the icons alone.
fn work_out(ctx: &egui::Context, theme: &Theme, menu: &Menu, screen: Rect, h: f32) -> Layout {
    // A column starts past its corner's triangle, which is the bar's height with the words level.
    let start = side(ctx, theme, menu.file.realms.label_style);
    let held: Vec<rb::Holds> = menu.realms.iter().map(|r| rb::holds(menu, r)).collect();
    let most = menu.file.realms.icon_height;
    let usual = most.min(rb::ROW_USUAL);
    let chosen = rb::display(ctx);
    let mut row = usual;
    let mut slots: Vec<Vec<rb::Slot>> = vec![Vec::new(); menu.realms.len()];
    let mut sides = Vec::new();
    for (top, bottom) in [(Corner::TopLeft, Corner::BottomLeft), (Corner::TopRight, Corner::BottomRight)] {
        let ends = [top, bottom].map(|c| menu.realms.iter().position(|r| r.corner == c));
        let two = ends.map(|i| i.map_or(rb::Holds::default(), |i| held[i]));
        let columns = two.iter().filter(|c| c.count() > 0).count() as f32;
        let gap = if columns > 1.0 { COLUMN_GAP } else { 0.0 };
        let room = screen.height() - 2.0 * start - gap;
        sides.push(rb::Side { buttons: two[0].count() + two[1].count(), columns, room });
        let (tall, shown) = rb::columns(two[0], two[1], room - columns * h, usual);
        row = row.min(tall);
        for (i, shown) in ends.into_iter().zip(shown) {
            if let Some(i) = i {
                slots[i] = held[i].slots(shown);
            }
        }
    }
    let (mut slant, mut air) = (h, 0.0);
    let mut show = match chosen {
        crate::gui::NavDisplayMode::TextOnly => rb::Show::Words,
        _ => rb::Show::Icons,
    };
    let both = chosen == crate::gui::NavDisplayMode::Both && screen.width() >= menu.file.realms.names_from;
    let under = || rb::named(&sides, h.min(rb::SLANT_NAMED), rb::named_least(theme), rb::named_most(screen.width(), most));
    if let Some(n) = both.then(under).flatten() {
        (row, slant, air, show) = (n.row, n.slant, n.air, rb::Show::Under);
        slots = held.iter().map(|c| c.slots(c.pages)).collect();
    }
    let widest = (menu.file.realms.names_width * rb::larger(row)).max(h);
    // One side bar's width: the icons' own, or what the names ask.
    let width = |left: bool, show: rb::Show| {
        let mine = menu.realms.iter().zip(&slots).filter(|(r, s)| r.corner.left() == left && !s.is_empty());
        let one = |r: &NavRealm, s: &[rb::Slot]| match show {
            rb::Show::Icons => h,
            rb::Show::Words => rb::names_width(ctx, theme, r, s).max(h),
            rb::Show::Under => rb::under_width(ctx, theme, r, s, row).clamp(h, widest),
        };
        mine.map(|(r, s)| one(r, s)).fold(0.0, f32::max)
    };
    // Both as wide as the wider one, so the page between them stands in the middle of the window whatever the
    // names are (2026-12-31: "Votes" is shorter than "Governance" was, and every page moved 5 to the right).
    let widths = |show: rb::Show| {
        let (l, r) = (width(true, show), width(false, show));
        if l.min(r) > 0.0 { (l.max(r), l.max(r)) } else { (l, r) }
    };
    let (mut left, mut right) = widths(show);
    if left + right > screen.width() * NAMES_SHARE {
        show = rb::Show::Icons;
        (left, right) = widths(show);
    }
    let placed = menu
        .realms
        .iter()
        .zip(slots)
        .map(|(r, slots)| {
            let xs = if r.corner.left() { screen.left()..=screen.left() + left } else { screen.right() - right..=screen.right() };
            let ys = |from: f32, to: f32| {
                if r.corner.top() {
                    screen.top() + start + from..=screen.top() + start + to
                } else {
                    screen.bottom() - start - to..=screen.bottom() - start - from
                }
            };
            let at = |from: f32, to: f32| Rect::from_x_y_ranges(xs.clone(), ys(from, to));
            let column = (!slots.is_empty()).then(|| at(0.0, air + slots.len() as f32 * row + slant));
            let spots = slots.into_iter().enumerate().map(|(k, s)| (s, at(air + k as f32 * row, air + (k + 1) as f32 * row))).collect();
            Placed { own: own_cell(ctx, theme, menu, r), spots, column }
        })
        .collect();
    Layout { placed, left, right, show, slant }
}

/// One realm's corner alone ([`cell`], its word measured): its click area with the words level.
fn own_cell(ctx: &egui::Context, theme: &Theme, menu: &Menu, r: &NavRealm) -> Rect {
    let style = menu.file.realms.label_style;
    cell(ctx.content_rect(), r.corner, style, side(ctx, theme, style), word_size(ctx, theme, corner_word(menu, r), is_round(corner_icon(menu, r), style)))
}

/// The word on `r`'s corner: its realm's, or the chat's where the corner is the chat button.
fn corner_word(menu: &Menu, r: &NavRealm) -> &'static str {
    if rb::is_chat(menu, r) { t("chat_box.button") } else { t_dyn(&r.label) }
}

/// The icon on `r`'s corner, by name: its realm's, or the chat's where the corner is the chat button.
fn corner_icon<'a>(menu: &Menu, r: &'a NavRealm) -> &'a str {
    if rb::is_chat(menu, r) { "chat" } else { &r.icon }
}

/// A column's shape in `rect` (13.25): the window's side, the end at the corner's bar, its inner side,
/// then its far end cut back to the window's side at 45 degrees, `slant` long. The two points at the
/// bar first, then the inner side's far end and the slant's: all but the first are its edge's.
pub fn column_shape(c: Corner, rect: Rect, slant: f32) -> Vec<Pos2> {
    let (outer, inner) = if c.left() { (rect.left(), rect.right()) } else { (rect.right(), rect.left()) };
    let (near, far) = if c.top() { (rect.top(), rect.bottom()) } else { (rect.bottom(), rect.top()) };
    let s = slant.min(rect.width()).min(rect.height());
    let d = inward(c);
    let mut out = vec![Pos2::new(outer, near), Pos2::new(inner, near), Pos2::new(inner, far - d.y * s), Pos2::new(inner - d.x * s, far)];
    // Wider than its slant is long (the names showing): the rest of its end is level.
    if rect.width() - s > 0.5 {
        out.push(Pos2::new(outer, far));
    }
    out
}

/// A corner's section (13.11): the part of a bar `bar` tall it holds, from its side of the window to
/// `reach` along the bar's inner side, then back to the window's edge at 45 degrees, so the edge along
/// the window is `bar` longer. The window's corner first, then the far end of the window's edge, the
/// turn, and the near end of the inner side: its edge runs from point 3 through 2 to 1.
pub fn section(screen: Rect, c: Corner, bar: f32, reach: f32) -> [Pos2; 4] {
    let p = corner_point(screen, c);
    let d = inward(c);
    [p, p + Vec2::new(d.x * (reach + bar), 0.0), p + Vec2::new(d.x * reach, d.y * bar), p + Vec2::new(0.0, d.y * bar)]
}

/// A band `w` wide along the outside of a section's slanted end, its inner side the slant itself: the
/// clock, Back and Forward on the top-left corner's section ([`TopLeftBands`]), the WIP badge, the size, the language and the bell on
/// the top-right one ([`TopRightBands`]), and the door on the bottom-left one (door.rs). Its points in the order of
/// [`section`]'s: the slant's window end, the band's, then the band's and the slant's inner ends; so a
/// band takes the next one on its own outer side as a section does.
pub fn sliver(section: &[Pos2; 4], c: Corner, w: f32) -> [Pos2; 4] {
    let out = Vec2::new(inward(c).x * w, 0.0);
    [section[1], section[1] + out, section[2] + out, section[2]]
}

/// How far a corner's section reaches from its side of the window along the bar's inner side: its
/// corner and [`WORD_GAP`] after it, or its column where that is wider (the names showing). Each
/// corner's band stands outside its slanted end ([`sliver`]).
fn reach(p: &Placed) -> f32 {
    (p.own.width() + WORD_GAP).max(p.column.map_or(0.0, |c| c.width()))
}

/// Where the top-left corner's section meets the window's top edge: the clock stands after it.
pub fn top_left_end(ctx: &egui::Context, theme: &Theme, menu: &Menu) -> f32 {
    let l = layout(ctx, theme, menu);
    let own = menu.realms.iter().zip(&l.placed).find(|(r, _)| r.corner == Corner::TopLeft).map_or(0.0, |(_, p)| reach(p) + row_height(ctx, theme));
    ctx.content_rect().left() + own
}

/// The bands on the top-left corner's slanted end, each on the outside of the one before and a step darker
/// (13.29): the clock, Back and Forward. The page's tabs go on from the last (parts_strip.rs).
pub struct TopLeftBands {
    /// The clock (clock.rs), where the bar has room for it.
    pub clock: Option<[Pos2; 4]>,
    pub back: [Pos2; 4],
    pub forward: [Pos2; 4],
}

impl TopLeftBands {
    /// The three on `section`, the top-left corner's; from the window's corner where no realm holds it.
    pub fn of(ctx: &egui::Context, theme: &Theme, menu: &Menu, from: Option<&[Pos2; 4]>) -> Self {
        let from = from.copied().unwrap_or_else(|| section(ctx.content_rect(), Corner::TopLeft, row_height(ctx, theme), 0.0));
        let clock = super::clock::fits(ctx, theme, menu).then(|| super::clock::band(ctx, theme, &from));
        let icon = icon_band_width(ctx, theme);
        let back = sliver(clock.as_ref().unwrap_or(&from), Corner::TopLeft, icon);
        TopLeftBands { clock, back, forward: sliver(&back, Corner::TopLeft, icon) }
    }
}

/// The bands on the top-right corner's slanted end, each on the outside of the one before (13.28,
/// 2026-12-23, the operator: "add the language selector to the left of the WIP button ... Then to the
/// left of that the notifcation bell"; 13.32, 2026-12-25: "add the UI scale button to the right of the
/// language button ... to the left of wip", all of them as narrow as WIP's and turned like it).
pub struct TopRightBands {
    /// The unfinished-software warning (wip_badge.rs), on every version before 1.0.
    pub wip: Option<[Pos2; 4]>,
    /// The size of everything (size_button.rs).
    pub size: [Pos2; 4],
    /// The language button (language_button.rs).
    pub language: [Pos2; 4],
    /// The bell (bell.rs), the last: the pop-up notices come out from under it.
    pub bell: [Pos2; 4],
}

impl TopRightBands {
    /// Them on `section`, the top-right corner's.
    pub fn of(ctx: &egui::Context, theme: &Theme, section: &[Pos2; 4]) -> Self {
        let w = narrow_band_width(ctx, theme);
        let next = |on: &[Pos2; 4]| sliver(on, Corner::TopRight, w);
        let wip = super::wip_badge::shown().then(|| next(section));
        let size = next(wip.as_ref().unwrap_or(section));
        let language = next(&size);
        TopRightBands { wip, size, language, bell: next(&language) }
    }

    /// Every one there is, from the corner outward.
    pub fn all(&self) -> impl Iterator<Item = [Pos2; 4]> {
        self.wip.into_iter().chain([self.size, self.language, self.bell])
    }
}

/// The width along the bar of a band whose words lie along its slant (13.13, 13.32): across the band,
/// square to the slant, the words' height and [`BAND_PAD`] each side, which along the bar is that times
/// the square root of two.
pub fn narrow_band_width(ctx: &egui::Context, theme: &Theme) -> f32 {
    std::f32::consts::SQRT_2 * (word(ctx, theme, "0", f32::INFINITY).size().y + 2.0 * BAND_PAD)
}

/// `words` in the bar's words' font (painted in the ink [`paint_along`] is given), smaller where their
/// length and height together are more than `room` (a long word along a slant only the bar's height tall).
fn word(ctx: &egui::Context, theme: &Theme, words: &str, room: f32) -> std::sync::Arc<egui::Galley> {
    let lay = |size: f32| ctx.fonts_mut(|f| f.layout_no_wrap(words.to_string(), FontId::proportional(size), Color32::PLACEHOLDER));
    let g = lay(theme.font_size_body);
    let long = g.size().x + g.size().y;
    if long > room && room > 0.0 { lay(theme.font_size_body * room / long) } else { g }
}

/// The angle of a band's slant, read left to right (13.13: what is written on it lies along it): down
/// to the right, 45 degrees, on the top-right corner's bands.
pub fn slant(band: &[Pos2; 4]) -> f32 {
    let v = band[3] - band[0];
    let v = if v.x < 0.0 { -v } else { v };
    v.y.atan2(v.x)
}

/// Write `words` along a band's slant, in its middle: a word L long and H tall turned 45 degrees stands
/// (L + H) / sqrt 2 tall, which the bar's height, less [`BAND_PAD`] above and below, holds.
pub fn paint_along(p: &Painter, theme: &Theme, band: &[Pos2; 4], words: &str, ink: Color32) {
    let rect = band_rect(band);
    let g = word(p.ctx(), theme, words, std::f32::consts::SQRT_2 * (rect.height() - 2.0 * BAND_PAD));
    p.add(turned(g, rect.center(), slant(band), ink));
}

/// `g` with its middle at `at`, turned by `angle`.
pub fn turned(g: std::sync::Arc<egui::Galley>, at: Pos2, angle: f32, ink: Color32) -> egui::epaint::TextShape {
    egui::epaint::TextShape::new(at - g.size() * 0.5, g, ink).with_angle_and_anchor(angle, Align2::CENTER_CENTER)
}

/// The section of the corner at `at`, for a test that looks for what stands on its slanted end.
#[cfg(test)]
pub(crate) fn sections_for_test(ctx: &egui::Context, theme: &Theme, menu: &Menu, at: Corner) -> [Pos2; 4] {
    sections(ctx, theme, menu).into_iter().find(|(r, _)| r.corner == at).expect("a realm in every corner").1
}

/// Where what stands at the top right meets the window's top edge, System's section and every band on its
/// slanted end ([`TopRightBands`]) included: the top bar's contents keep left of it (bar.rs).
pub fn top_right_start(ctx: &egui::Context, theme: &Theme, menu: &Menu) -> f32 {
    let system = sections(ctx, theme, menu).into_iter().find(|(r, _)| r.corner == Corner::TopRight);
    system.map_or(ctx.content_rect().right(), |(_, s)| TopRightBands::of(ctx, theme, &s).bell[1].x)
}

/// A section's edge: its realm's full colour at the theme's active width, lit or not (13.13, the
/// operator: "The corner widgets should all have active borders where the vignette runs along"; and
/// "In a couple shots the play button has no border just showing the text", the dimmed edge of 13.11
/// all but lost on the bar).
fn edge(theme: &Theme, r: &NavRealm) -> Stroke {
    Stroke::new(theme.nav_active_border_width, shades(theme, r).middle)
}

/// The lit corner's word (13.12, the operator: "The active page text and/or icon could also do the
/// animated RGB effect"): the menu's channeling colour, the one the two rows' active button takes
/// (escape_menu.rs `channeling_color`: the RGB cycle by default; the theme's active border animation
/// and its animations switch decide, white when it is solid or off), lifted toward white until it
/// reads at 4.5 to 1 on `ground`, its section's shade. A computer draws every frame, so the cycle moves
/// with no frame asked for; the icon keeps its ink on its triangle, where a cycling colour would not read.
pub fn lit_word(ctx: &egui::Context, theme: &Theme, attack_pulse: bool, ground: Color32) -> Color32 {
    let ink = theme.realm_ink_on(ground);
    let c = em::channeling_color(theme, em::menu_time(ctx, attack_pulse), attack_pulse, ink);
    readable(c, ink, ground)
}

/// `c`, lifted toward `light` a tenth at a time until it stands out from `bg` at 4.5 to 1 (WCAG's for
/// words); `light` itself when no step does.
fn readable(c: Color32, light: Color32, bg: Color32) -> Color32 {
    (0..=10).map(|k| c.lerp_to_gamma(light, k as f32 / 10.0)).find(|&m| contrast(m, bg) >= 4.5).unwrap_or(light)
}

/// A band's middle ([`sliver`]): as wide as the band and as tall as its bar, where its badge stands
/// (the WIP letters, the chat button) and takes clicks.
pub fn band_rect(band: &[Pos2; 4]) -> Rect {
    let (top, bottom) = (band[0].y.min(band[3].y), band[0].y.max(band[3].y));
    let mid = band.iter().map(|p| p.x).sum::<f32>() / 4.0;
    let half = (band[1].x - band[0].x).abs() / 2.0;
    Rect::from_x_y_ranges(mid - half..=mid + half, top..=bottom)
}

/// A band's shape: `fill`, edged in its own colour, or in white at the active width while `strong`
/// (under the pointer, or what it opens is open).
pub fn band_shape(theme: &Theme, band: &[Pos2; 4], fill: Color32, strong: bool) -> Shape {
    // Under the pointer, the hover outline in a colour that stands out from the band (white vanished
    // on the clock's light pink, 2026-12-17), drawn inside the band's edge: centred on it, half of
    // it fell on the dark bar beside the band and the rest was a hairline.
    let edge: egui::epaint::PathStroke = if strong {
        egui::epaint::PathStroke::from(theme.hover_stroke_on(fill)).inside()
    } else {
        Stroke::new(crate::gui::theme::LINE, fill).into()
    };
    Shape::convex_polygon(band.to_vec(), fill, edge)
}

/// Paint a band with `words` along its slant (the WIP badge, the size, the language): `fill`, its edge white
/// while it is `strong`, the keyboard's ring while it holds the keyboard, and the words in `ink`.
#[allow(clippy::too_many_arguments)]
pub fn paint_word_band(p: &Painter, theme: &Theme, band: &[Pos2; 4], fill: Color32, ink: Color32, words: &str, strong: bool, focused: bool) {
    p.add(band_shape(theme, band, fill, strong));
    if focused {
        p.add(Shape::closed_line(band.to_vec(), theme.focus_stroke_on(fill)));
    }
    paint_along(p, theme, band, words, ink);
}

/// Paint a band holding one icon (the door): `fill`, its icon `name` in its
/// middle at the menu's icon size in `ink`, its edge white while it is `strong`, and the keyboard's ring
/// while it holds the keyboard.
#[allow(clippy::too_many_arguments)]
pub fn paint_icon_band(p: &Painter, theme: &Theme, band: &[Pos2; 4], fill: Color32, ink: Color32, name: &str, strong: bool, focused: bool) {
    p.add(band_shape(theme, band, fill, strong));
    if focused {
        p.add(Shape::closed_line(band.to_vec(), theme.focus_stroke_on(fill)));
    }
    let rect = band_rect(band);
    let square = Rect::from_center_size(rect.center(), Vec2::splat(theme.nav_icon_size.min(rect.height())));
    if let Some(icon) = crate::gui::widgets::icons::named(name) {
        icon.paint(p, square, ink);
    }
}

/// How wide a word is beside a band's icon, with the space between them (the door's; at most this long in any language), or
/// nothing in a narrow window, where the bar has no room for it.
pub fn word_room(ctx: &egui::Context, theme: &Theme, words: &str) -> f32 {
    if ctx.content_rect().width() < WORDS_FROM { 0.0 } else { word(ctx, theme, words, WORD_MOST).size().x + theme.spacing_sm }
}
const WORDS_FROM: f32 = 900.0;
const WORD_MOST: f32 = 180.0;

/// [`paint_icon_band`] with a word before its icon, both in the middle.
#[allow(clippy::too_many_arguments)]
pub fn paint_named_band(ui: &egui::Ui, theme: &Theme, band: &[Pos2; 4], fill: Color32, ink: Color32, (name, words): (&str, &str), strong: bool, focused: bool) {
    let (p, room) = (ui.painter(), word_room(ui.ctx(), theme, words));
    if room <= 0.0 {
        return paint_icon_band(p, theme, band, fill, ink, name, strong, focused);
    }
    p.add(band_shape(theme, band, fill, strong));
    if focused {
        p.add(Shape::closed_line(band.to_vec(), theme.focus_stroke_on(fill)));
    }
    let rect = band_rect(band);
    let side = theme.nav_icon_size.min(rect.height());
    let left = rect.center().x - 0.5 * (room + side);
    let g = word(ui.ctx(), theme, words, WORD_MOST);
    p.galley(Pos2::new(left, rect.center().y - 0.5 * g.size().y), g, ink);
    if let Some(icon) = crate::gui::widgets::icons::named(name) {
        icon.paint(p, Rect::from_center_size(Pos2::new(left + room + 0.5 * side, rect.center().y), Vec2::splat(side)), ink);
    }
}

/// The band after the door's, along Play's side of the bar at the bottom (prep_band.rs): `w` wide, or less where that
/// would meet the chat's corner. None where the bars are not drawn this pass, or no realm holds that corner.
pub fn after_door(ctx: &egui::Context, theme: &Theme, w: f32) -> Option<[Pos2; 4]> {
    drawn(ctx)?;
    let menu = navigation::menu();
    let all = sections(ctx, theme, &menu);
    let at = |c: Corner| all.iter().find(|(r, _)| r.corner == c).map(|(_, s)| *s);
    let s = at(Corner::BottomLeft)?;
    let door = super::door::band(ctx, theme, &s);
    let end = at(Corner::BottomRight).map_or(ctx.content_rect().right(), |b| band_rect(&b).left());
    Some(sliver(&door, Corner::BottomLeft, w.min(end - WORD_GAP - door[1].x).max(0.0)))
}

/// The width along the bar of a band holding one icon the size of the top bar's corner buttons (the
/// door's, Back's, Forward's): a square stands inside a 45-degree band the bar's height tall when the band is
/// twice its side wide, and [`BAND_PAD`] each side.
pub fn icon_band_width(ctx: &egui::Context, theme: &Theme) -> f32 {
    2.0 * em::corner_size(ctx, theme) + 2.0 * BAND_PAD
}

/// The tint in the lit realm's colour (13.12, the operator: "add a vignette to the interior window
/// area of the color of the page"; 13.13: "that vignette should be into those black bar spots so the
/// window looks fuller. The vignette should adjust to fit the corner widget shape/size"): the colour
/// at the theme's `realm_area_alpha` along the window's four edges and round every corner's section,
/// band and triangle ([`frame_shapes`]), fading to nothing `realm_area_depth` of the window's
/// shorter side in ([`vignette_mesh`]). On the page's paint-only layer (gui/layers.rs `painter`):
/// over the page and the bars, under the page's windows and popups, taking no clicks; it is cut
/// round the corners' shapes, so it never lies on them. Nothing on a page in no realm, or at 0.
///
/// WITH THE CHAT BOX OPEN (13.17, the operator, 2026-12-18: "The chat would have the blue facing
/// inwards to the chat and the red of life would adjust to the edge of the expanded chat"): the box
/// is one more shape the page's tint keeps off and runs along, and inside it the chat's realm colour
/// ([`chat_colour`], Society's blue) faces inward from its edges, at the same strength, as deep as
/// the box's shorter side times the theme's depth. The inner tint is the chat's whatever the page:
/// on a Society page the two blues meet at the box's edge.
fn vignette(ctx: &egui::Context, theme: &Theme, state: &GuiState) {
    let (alpha, depth) = (theme.realm_area_alpha.clamp(0.0, 1.0), theme.realm_area_depth.clamp(0.0, 0.5));
    if alpha <= 0.0 || depth <= 0.0 {
        return;
    }
    let menu = navigation::menu();
    let screen = ctx.content_rect();
    let chat_box = crate::gui::chat_box::rect(ctx, theme, state);
    let painter = layers::painter(ctx, Id::unique(VIGNETTE_ID), Layer::Page);
    if let Some(r) = lit(&menu, state).and_then(|i| menu.realms.get(i)) {
        let mut shapes = frame_shapes(ctx, theme, &menu);
        shapes.extend(chat_box.map(|b| vec![b.left_top(), b.right_top(), b.right_bottom(), b.left_bottom()]));
        let mesh = vignette_mesh(screen, &shapes, shades(theme, r).middle, alpha, screen.width().min(screen.height()) * depth);
        painter.add(Shape::mesh(mesh));
    }
    if let (Some(b), Some(c)) = (chat_box, chat_colour(theme)) {
        painter.add(Shape::mesh(vignette_mesh(b, &[], c, alpha, b.width().min(b.height()) * depth)));
    }
}

/// The chat's realm colour: the realm whose groups hold the Chat page (Society's, as shipped), for
/// the chat box's edge and its inward tint (13.17). None while no realm holds the Chat page.
pub fn chat_colour(theme: &Theme) -> Option<Color32> {
    let menu = navigation::menu();
    menu.realm_of(GuiPage::Chat, "").and_then(|i| menu.realms.get(i)).map(|r| shades(theme, r).middle)
}

/// What the corners stand on this frame, each a convex shape the tint keeps off and runs along
/// (13.13): every corner's section and column, the bands on their slanted ends (the clock, Back and
/// Forward; the WIP badge, the size, the language and the bell; the door), the tabs of the pages folded together
/// where they stand in the top bar (parts_strip.rs), and every slanted corner's triangle, which reaches
/// over the page's corner (a level one's is inside its section).
fn frame_shapes(ctx: &egui::Context, theme: &Theme, menu: &Menu) -> Vec<Vec<Pos2>> {
    let screen = ctx.content_rect();
    let side = side(ctx, theme, menu.file.realms.label_style);
    let mut out: Vec<Vec<Pos2>> = column_shapes(ctx, theme, menu).into_iter().map(|(_, s)| s).collect();
    for (r, s) in sections(ctx, theme, menu) {
        match r.corner {
            Corner::TopLeft => {
                let b = TopLeftBands::of(ctx, theme, menu, Some(&s));
                out.extend(b.clock.into_iter().chain([b.back, b.forward]).map(|b| b.to_vec()));
            }
            Corner::TopRight => {
                out.extend(TopRightBands::of(ctx, theme, &s).all().map(|b| b.to_vec()));
            }
            Corner::BottomLeft => out.push(super::door::band(ctx, theme, &s).to_vec()),
            _ => {}
        }
        out.push(s.to_vec());
        // A level corner's triangle lies inside its section: nothing more to keep off or cut round.
        if menu.file.realms.label_style == LabelStyle::Diagonal {
            out.push(triangle(screen, r.corner, side).to_vec());
        }
    }
    out.extend(super::parts_strip::in_bar(ctx).map(|b| b.to_vec()));
    out
}

/// The tint's mesh (13.13): `c` at `alpha` along the edges of `screen` and of the convex `shapes`,
/// fading to nothing `depth` points from the nearest ([`distance`]). A grid of cells half `depth`
/// across ([`CELL_MIN`] to [`CELL_MAX`]), only those near enough an edge to take any colour; a cell
/// touching a shape's box is cut exactly round it ([`outside`]), so no part of the mesh lies on a
/// shape, and the rest share their corners.
fn vignette_mesh(screen: Rect, shapes: &[Vec<Pos2>], c: Color32, alpha: f32, depth: f32) -> egui::Mesh {
    let mut m = egui::Mesh::default();
    if alpha <= 0.0 || depth <= 0.0 || screen.width() <= 0.0 || screen.height() <= 0.0 {
        return m;
    }
    let boxes: Vec<Rect> = shapes.iter().map(|s| Rect::from_points(s)).collect();
    // Past this far from the window's edges every point is clear: no shape reaches further in
    // ([`reach_in`]), and the colour is gone `depth` from the nearest.
    let far = shapes.iter().map(|s| reach_in(screen, s)).fold(0.0, f32::max) + depth;
    let tint = |p: Pos2| c.gamma_multiply(alpha * (1.0 - distance(screen, shapes, &boxes, far, p) / depth).max(0.0));
    let step = (depth / 2.0).clamp(CELL_MIN, CELL_MAX);
    let (cols, rows) = ((screen.width() / step).ceil() as usize, (screen.height() / step).ceil() as usize);
    // The last line of the grid on the window's edge exactly (a fraction of 1, not a sum of steps).
    let at = |i: usize, j: usize| Pos2::new(screen.left() + screen.width() * (i as f32 / cols as f32), screen.top() + screen.height() * (j as f32 / rows as f32));
    // The mesh's point at each grid corner, made the first time a cell asks for it.
    let mut grid = vec![u32::MAX; (cols + 1) * (rows + 1)];
    let mut grid_point = |m: &mut egui::Mesh, i: usize, j: usize| {
        let k = j * (cols + 1) + i;
        if grid[k] == u32::MAX {
            grid[k] = m.vertices.len() as u32;
            m.colored_vertex(at(i, j), tint(at(i, j)));
        }
        grid[k]
    };
    // Only the rows and columns within `far` of an edge can take colour: the rest are not visited.
    let (ring_rows, ring_cols) = (((far / screen.height()) * rows as f32).ceil() as usize, ((far / screen.width()) * cols as f32).ceil() as usize);
    for j in 0..rows {
        let across = j < ring_rows || j + ring_rows >= rows;
        let visited = (0..cols).filter(|&i| across || i < ring_cols || i + ring_cols >= cols);
        for i in visited {
            let quad = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
            // Clear all over: its point nearest an edge (one of its corners) is past `far`.
            if quad.iter().all(|&p| edge_distance(screen, p) >= far) {
                continue;
            }
            let cell = Rect::from_min_max(quad[0], quad[2]);
            if !boxes.iter().any(|b| b.intersects(cell)) {
                let v = [grid_point(&mut m, i, j), grid_point(&mut m, i + 1, j), grid_point(&mut m, i + 1, j + 1), grid_point(&mut m, i, j + 1)];
                m.add_triangle(v[0], v[1], v[2]);
                m.add_triangle(v[0], v[2], v[3]);
                continue;
            }
            let mut pieces = vec![quad.to_vec()];
            for (s, _) in shapes.iter().zip(&boxes).filter(|(_, b)| b.intersects(cell)) {
                pieces = pieces.iter().flat_map(|piece| outside(piece, s)).collect();
            }
            for piece in pieces {
                let base = m.vertices.len() as u32;
                for &p in &piece {
                    m.colored_vertex(p, tint(p));
                }
                for k in 1..piece.len() as u32 - 1 {
                    m.add_triangle(base, base + k, base + k + 1);
                }
            }
        }
    }
    m
}

/// How far `p` is from the nearest edge of `screen` (inside it).
fn edge_distance(screen: Rect, p: Pos2) -> f32 {
    (p.x - screen.left()).min(screen.right() - p.x).min(p.y - screen.top()).min(screen.bottom() - p.y)
}

/// At most how far in from the window's edges `shape` reaches: its box's least reach from any one
/// edge (no point of it is further than that from that edge).
fn reach_in(screen: Rect, shape: &[Pos2]) -> f32 {
    let b = Rect::from_points(shape);
    (b.bottom() - screen.top()).min(screen.bottom() - b.top()).min(b.right() - screen.left()).min(screen.right() - b.left()).max(0.0)
}

/// How far `p` is from the nearest of the window's edges and the `shapes` (0 inside one), `far` at
/// most; a shape whose box (`boxes`) is no nearer than the nearest so far is not looked at.
fn distance(screen: Rect, shapes: &[Vec<Pos2>], boxes: &[Rect], far: f32, p: Pos2) -> f32 {
    let mut d = edge_distance(screen, p).min(far);
    for (s, b) in shapes.iter().zip(boxes) {
        if b.distance_sq_to_pos(p) < d * d {
            d = d.min(polygon_distance(s, p));
        }
    }
    d
}

/// How far `p` is from the convex polygon `s`: 0 inside it or on its side, else to its nearest side.
fn polygon_distance(s: &[Pos2], p: Pos2) -> f32 {
    let turn = signed_area(s).signum();
    let n = s.len();
    if turn != 0.0 && (0..n).all(|i| turn * cross(s[(i + 1) % n] - s[i], p - s[i]) >= 0.0) {
        return 0.0;
    }
    (0..n)
        .map(|i| {
            let (a, b) = (s[i], s[(i + 1) % n]);
            let ab = b - a;
            let t = ((p - a).dot(ab) / ab.length_sq().max(f32::EPSILON)).clamp(0.0, 1.0);
            (a + ab * t).distance(p)
        })
        .fold(f32::INFINITY, f32::min)
}

/// The parts of the convex polygon `piece` outside the convex polygon `k`: one beyond each side of
/// `k` and within the sides before it, so together they cover what is left and never overlap.
fn outside(piece: &[Pos2], k: &[Pos2]) -> Vec<Vec<Pos2>> {
    let turn = signed_area(k).signum();
    if turn == 0.0 {
        return vec![piece.to_vec()];
    }
    let mut rest = piece.to_vec();
    let mut out = Vec::new();
    for i in 0..k.len() {
        let (a, b) = (k[i], k[(i + 1) % k.len()]);
        let side = |p: Pos2| turn * cross(b - a, p - a);
        let beyond = clip(&rest, |p| -side(p));
        if signed_area(&beyond).abs() > SLIVER {
            out.push(beyond);
        }
        rest = clip(&rest, side);
        if rest.len() < 3 {
            break;
        }
    }
    out
}

/// The part of the convex polygon `poly` where `f` is not negative (one side of a line).
fn clip(poly: &[Pos2], f: impl Fn(Pos2) -> f32) -> Vec<Pos2> {
    let mut out = Vec::with_capacity(poly.len() + 2);
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        let (fa, fb) = (f(a), f(b));
        if fa >= 0.0 {
            out.push(a);
        }
        if (fa >= 0.0) != (fb >= 0.0) {
            out.push(a + (b - a) * (fa / (fa - fb)));
        }
    }
    out
}

/// A polygon's area, positive when its points turn as the screen's x towards y.
fn signed_area(s: &[Pos2]) -> f32 {
    (0..s.len()).map(|i| cross(s[i].to_vec2(), s[(i + 1) % s.len()].to_vec2())).sum::<f32>() / 2.0
}

fn cross(a: Vec2, b: Vec2) -> f32 {
    a.x * b.y - a.y * b.x
}

/// Every corner's section this frame with its realm: in its bar (the top one or the bottom), as far
/// along it as [`reach`] says.
fn sections<'m>(ctx: &egui::Context, theme: &Theme, menu: &'m Menu) -> Vec<(&'m NavRealm, [Pos2; 4])> {
    let screen = ctx.content_rect();
    let h = row_height(ctx, theme);
    let l = layout(ctx, theme, menu);
    menu.realms.iter().zip(&l.placed).map(|(r, p)| (r, section(screen, r.corner, h, reach(p)))).collect()
}

/// Every corner's column this frame with its realm ([`column_shape`]).
fn column_shapes<'m>(ctx: &egui::Context, theme: &Theme, menu: &'m Menu) -> Vec<(&'m NavRealm, Vec<Pos2>)> {
    let l = layout(ctx, theme, menu);
    menu.realms.iter().zip(&l.placed).filter_map(|(r, p)| p.column.map(|c| (r, column_shape(r.corner, c, l.slant)))).collect()
}

/// The sections of the corners in one bar (the top one, or the bottom), painted on that bar's painter
/// `p` before what stands in the bar. Returns each painted section with its corner: the bands stand on
/// their slanted ends (the clock and the WIP badge in the top bar, bar.rs; the door in the bottom one,
/// [`bottom_bar`]).
pub fn paint_sections(ctx: &egui::Context, theme: &Theme, p: &Painter, top: bool) -> Vec<(Corner, [Pos2; 4])> {
    let menu = navigation::menu();
    let l = layout(ctx, theme, &menu);
    let mut painted = Vec::new();
    for ((r, s), at) in sections(ctx, theme, &menu).into_iter().zip(&l.placed).filter(|((r, _), _)| r.corner.top() == top) {
        p.add(Shape::convex_polygon(s.to_vec(), shades(theme, r).deep, Stroke::NONE));
        // Its edge starts at its column's inner side: the two are one shape, no line between them.
        let start = at.column.map_or(s[3], |c| Pos2::new(if r.corner.left() { c.right() } else { c.left() }, s[3].y));
        p.add(Shape::line(vec![start, s[2], s[1]], edge(theme, r)));
        painted.push((r.corner, s));
    }
    painted
}

/// The realm lit this frame: the one the Menu shows, on the Menu page; else the page on screen's.
pub fn lit(menu: &Menu, state: &GuiState) -> Option<usize> {
    if state.shell.active_page == GuiPage::Menu {
        return state.shell.nav.realm.as_deref().and_then(|id| menu.realm_index(id));
    }
    menu.realm_of(state.shell.active_page, &state.shell.active_dev_section)
}

/// A realm's three shades, from its token (navigation.rs refuses a file naming one that is none).
pub fn shades(theme: &Theme, r: &NavRealm) -> RealmShades {
    navigation::realm_shades_of(&r.colour).map_or_else(|| theme.realm_system(), |s| s(theme))
}

/// A realm's own colour: the middle one of its shades, on its headings, edges and tint.
pub fn colour(theme: &Theme, r: &NavRealm) -> Color32 {
    shades(theme, r).middle
}

/// The shades of the realm the menu file puts at the corner `at`, so a moved corner takes its bands along.
pub fn shades_at(theme: &Theme, at: Corner) -> RealmShades {
    navigation::menu().realms.iter().find(|r| r.corner == at).map_or(theme.realm_system(), |r| shades(theme, r))
}

/// The colour of the band beside the corner at `at` (the clock's, the door's): its
/// realm's middle shade.
pub fn band_colour(theme: &Theme, at: Corner) -> Color32 {
    shades_at(theme, at).middle
}

/// Open a realm's table of contents: the Menu page holding that realm alone. Over the page on screen
/// (a step From it, so Back returns there), or in place when the Menu is already open.
pub fn open_realm(state: &mut GuiState, id: &str) {
    state.shell.nav.realm = Some(id.to_string());
    if state.shell.active_page != GuiPage::Menu {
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
    if contrast(light, fill) >= contrast(dark, fill) {
        light
    } else {
        dark
    }
}

/// WCAG's contrast ratio between two colours: 1 (the same) to 21 (black on white).
fn contrast(a: Color32, b: Color32) -> f32 {
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// A colour's relative luminance (WCAG 2.x), from its sRGB.
fn luminance(c: Color32) -> f32 {
    let lin = |v: u8| egui::ecolor::linear_f32_from_gamma_u8(v);
    0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b())
}

/// Draw the top-left corner (Life's) and its column, before the top bar's contents: the keyboard
/// reaches the corners in the order they read, the top bar first (egui's Tab follows the order controls
/// are made in a frame): Life and its pages, the clock, Back, Forward, the tabs of the pages folded
/// together, the bell, the language button, the WIP badge, System and its pages, then Play and its pages, the door, and the chat corner with Society's pages (13.6 item 7:
/// the corners named in a fixed order; red before 2026-12-17, when all four came after the door:
/// corners_tests.rs `tab_reads_the_bars_left_to_right`). escape_menu.rs `draw_nav_bar` calls it when
/// [`on`], then bar.rs, then [`draw`].
pub fn draw_first(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    names_key(ctx, state);
    draw_corners(ctx, theme, state, |c| c == Corner::TopLeft);
}

/// The key that presses the question mark (13.33; `show_names` in data/keybinds.toml). While words are being typed it
/// types.
fn names_key(ctx: &egui::Context, state: &GuiState) {
    let keys = &state.prefs.keybinds;
    let pressed = ctx.input(|i| i.events.iter().any(|e| keys.egui_pressed(humanity_core::input::bindings::GameAction::ShowNames, e)));
    if pressed && !ctx.text_edit_focused() {
        crate::gui::widgets::hint::every::toggle(ctx);
    }
}

/// Draw the rest of the corners for this frame, after the top bar (bar.rs, between the top two):
/// System's corner, then the bottom bar between Play's and Society's (the door on Play's section), and
/// the side bars the columns stand in. The tint comes later in the frame ([`tint`]), once the chat box has its place.
pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    draw_corners(ctx, theme, state, |c| c == Corner::TopRight);
    draw_corners(ctx, theme, state, |c| c == Corner::BottomLeft);
    bottom_bar(ctx, theme, state);
    draw_corners(ctx, theme, state, |c| c == Corner::BottomRight);
    side_bars(ctx, theme);
}

/// The room down each side of the window that the corners' columns stand in, the page's own colour:
/// added after the top bar and the bottom one and before the page, so egui lays the page between them.
fn side_bars(ctx: &egui::Context, theme: &Theme) {
    let l = layout(ctx, theme, &navigation::menu());
    for (panel, w) in [(egui::Panel::left(LEFT_ID), l.left), (egui::Panel::right(RIGHT_ID), l.right)] {
        if w > 0.0 {
            let panel = panel.exact_size(w).resizable(false).frame(Frame::NONE.fill(theme.bg_primary())).show_separator_line(false);
            ctx.root_ui(|root| panel.show(root, |_| {}));
        }
    }
    note_drawn(ctx, l.left, l.right);
}

/// Note that the bars were drawn this pass, for [`tint`], and how wide the side bars are, for what
/// stands clear of them by itself ([`sides`]): none on a phone showing the realms (escape_menu.rs
/// `draw_nav_bar`), which has no corners to run round.
pub fn note_drawn(ctx: &egui::Context, left: f32, right: f32) {
    // The pass number first: asking for it inside `data_mut` waits for ever on the lock that holds.
    let pass = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| d.insert_temp(Id::unique(TINT_KEY), (pass, left, right)));
}

/// The bars drawn this pass ([`note_drawn`]).
fn drawn(ctx: &egui::Context) -> Option<(f32, f32)> {
    let pass = ctx.cumulative_pass_nr();
    ctx.data(|d| d.get_temp::<(u64, f32, f32)>(Id::unique(TINT_KEY))).filter(|(at, ..)| *at == pass).map(|(_, l, r)| (l, r))
}

/// How wide the side bars drawn this pass are, left and right (0 with none): what is placed by the
/// whole window rather than by the room the panels leave (dialogs, toasts, the chat box; gui/
/// bottom_strip.rs `room_above`) stands between them.
pub fn sides(ctx: &egui::Context) -> (f32, f32) {
    drawn(ctx).unwrap_or_default()
}

/// Where the hint of what stands at `rect` in a bar opens (widgets/hint.rs `hint_at`): on the page's
/// side of the bar, level with its start or its end, whichever is nearer the window's side, and clear of
/// the columns, so it covers nothing in the bar and no icon.
pub fn hint_spot(ctx: &egui::Context, theme: &Theme, rect: Rect) -> (Pos2, Align2) {
    let screen = ctx.content_rect();
    let h = row_height(ctx, theme) + SLOPE_GAP;
    let l = layout(ctx, theme, &navigation::menu());
    let left = rect.center().x < screen.center().x;
    let x = if left { rect.left().max(screen.left() + l.left) } else { rect.right().min(screen.right() - l.right) };
    match (left, rect.center().y < screen.center().y) {
        (true, true) => (Pos2::new(x, screen.top() + h), Align2::LEFT_TOP),
        (false, true) => (Pos2::new(x, screen.top() + h), Align2::RIGHT_TOP),
        (true, false) => (Pos2::new(x, screen.bottom() - h), Align2::LEFT_BOTTOM),
        (false, false) => (Pos2::new(x, screen.bottom() - h), Align2::RIGHT_BOTTOM),
    }
}

/// The window between the two columns down its sides: from, to. What opens under a band stands in it, so
/// it covers no icon (size_button.rs).
pub fn between_columns(ctx: &egui::Context, theme: &Theme) -> (f32, f32) {
    let (screen, l) = (ctx.content_rect(), layout(ctx, theme, &navigation::menu()));
    (screen.left() + l.left, screen.right() - l.right)
}

/// The tint for this frame (13.12, 13.13, 13.17), drawn once the chat box has its place: the frame
/// calls it after the box (engine/frame_ui_run.rs), so the tint splits round the box that is drawn,
/// not round where it stood before the update line moved it. Nothing on a frame the bars were not
/// drawn ([`note_drawn`]); on a phone showing the realms, the phone's own ([`phone_vignette`]).
pub fn tint(ctx: &egui::Context, theme: &Theme, state: &GuiState) {
    if drawn(ctx).is_none() {
        return;
    }
    if phone_realms(state) {
        phone_vignette(ctx, theme, state);
    } else {
        vignette(ctx, theme, state);
    }
}

/// A phone's tint (13.21): the lit realm's colour along the screen's edges, as strong and as deep as
/// the computer's, kept off the one-row bar (or the Menu page's header, the same height) and running
/// along its foot. A phone has no corners or bands to keep off, and its chat button opens the Chat
/// page, never the box. Nothing on a page in no realm.
fn phone_vignette(ctx: &egui::Context, theme: &Theme, state: &GuiState) {
    let (alpha, depth) = (theme.realm_area_alpha.clamp(0.0, 1.0), theme.realm_area_depth.clamp(0.0, 0.5));
    if alpha <= 0.0 || depth <= 0.0 {
        return;
    }
    let menu = navigation::menu();
    let Some(r) = lit(&menu, state).and_then(|i| menu.realms.get(i)) else {
        return;
    };
    let screen = ctx.content_rect();
    let foot = (screen.top() + em::rows_height(ctx, theme)).min(screen.bottom());
    let bar = vec![screen.left_top(), Pos2::new(screen.right(), screen.top()), Pos2::new(screen.right(), foot), Pos2::new(screen.left(), foot)];
    let painter = layers::painter(ctx, Id::unique(VIGNETTE_ID), Layer::Page);
    painter.add(Shape::mesh(vignette_mesh(screen, &[bar], shades(theme, r).middle, alpha, screen.width().min(screen.height()) * depth)));
}

/// Draw the corners `which` picks, each with its column after it (so Tab goes from the corner along its
/// pages), and do what the one pressed does (realm_buttons.rs `opens`): open its realm's own page, its
/// one page or its table of contents; and what was pressed in its column: a page, More, its table of
/// contents, or the question mark, every button's name (widgets/hint/every.rs). The chat's corner (13.38) presses the chat button, lit
/// while the box is open or the Chat page shows. The lit word's colour is worked out only when the lit corner is among them.
fn draw_corners(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, which: impl Fn(Corner) -> bool) {
    let menu = navigation::menu();
    let lit = lit(&menu, state);
    let here = menu.realm_button(state.shell.active_page, &state.shell.active_dev_section).map(|(_, b)| b.id.clone());
    let placed = layout(ctx, theme, &menu);
    let mut chosen: Option<String> = None;
    let mut page: Option<NavButton> = None;
    let mut chat = false;
    for (i, r) in menu.realms.iter().enumerate().filter(|(_, r)| which(r.corner)) {
        let p = &placed.placed[i];
        let button = rb::is_chat(&menu, r).then(|| chat_box::shown(state));
        let box_top = button.as_ref().and_then(|_| chat_box::rect(ctx, theme, state)).map(|b| b.top());
        let word = button.as_ref().map_or(lit == Some(i), |b| b.open).then(|| lit_word(ctx, theme, state.acting.attack_pulse_active, shades(theme, r).deep));
        let (pressed, stop) = corner(ctx, theme, &menu, r, p.own, word, button.as_ref(), box_top);
        match column(ctx, theme, r, p, &placed, here.as_deref(), state.acting.attack_pulse_active) {
            Some(rb::Pressed::Page(b)) => page = Some(b),
            Some(rb::Pressed::More) => chosen = Some(r.id.clone()),
            Some(rb::Pressed::Names) => crate::gui::widgets::hint::every::toggle(ctx),
            None => {}
        }
        // The realm's table of contents closed while the keyboard was in it: what opened it takes the
        // keyboard back, More where its column holds it (13.22), else its corner (the Menu button did
        // before the corners lost it, 13.19). Not while the Menu still shows: it sets the flag on
        // every frame the keyboard is in it.
        if state.shell.active_page != GuiPage::Menu && state.shell.nav.realm.as_deref() == Some(r.id.as_str()) && super::take_return_focus(ctx) {
            if p.spots.iter().any(|(s, _)| *s == rb::Slot::More) {
                ctx.memory_mut(|m| m.request_focus(rb::more_id(&r.id)));
            } else {
                stop.request_focus();
            }
        }
        match rb::opens(&menu, r) {
            _ if button.is_some() => chat |= pressed,
            rb::Opens::Page(b) if pressed => page = Some(b.clone()),
            rb::Opens::Contents if pressed => chosen = Some(r.id.clone()),
            _ => {}
        }
    }
    if chat {
        chat_box::press(state);
    }
    if let Some(b) = page {
        // As a row of the Menu opens it (a step beside the page you were on; the Menu's own step
        // goes first when a corner is pressed over the Menu).
        super::choose(state, &b);
    } else if let Some(id) = chosen {
        open_realm(state, &id);
    }
}

/// The bar along the bottom: room for the bottom two corners, its middle free, the page's
/// own colour but for the two corners' sections ([`paint_sections`]) and the door on Play's
/// (door.rs). Added before the warning strip (gui/bottom_strip.rs), so egui stacks it outermost, at
/// the window's edge.
fn bottom_bar(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let h = row_height(ctx, theme);
    // Windows anchored to the screen's bottom (dialogs, toasts, the chat videos' dock, the first
    // minutes' card) stand on `bottom_strip::height`: the bar counts in it, so they stand on it too.
    crate::gui::bottom_strip::add_height(ctx, h);
    ctx.root_ui(|root| {
        egui::Panel::bottom(BOTTOM_ID)
            .exact_size(h)
            .frame(Frame::NONE.fill(theme.bg_primary()))
            .show_separator_line(false)
            .show(root, |ui| {
                let p = ui.painter().with_clip_rect(ui.max_rect());
                let painted = paint_sections(ctx, theme, &p, false);
                if let Some((_, s)) = painted.iter().find(|(c, _)| *c == Corner::BottomLeft) {
                    super::door::draw(ui, theme, state, &super::door::band(ctx, theme, s));
                }
            })
    });
}

/// One realm's column (13.25) where the layout put it (`p`): its ground, a step darker than its corner's word, edged in its realm's colour down
/// its inner side and along its slanted end, and its buttons (realm_buttons.rs `column`), on the corners'
/// own layer. What was pressed in it, if anything.
fn column(ctx: &egui::Context, theme: &Theme, r: &NavRealm, p: &Placed, all: &Layout, here: Option<&str>, attack_pulse: bool) -> Option<rb::Pressed> {
    let rect = p.column?;
    let shape = column_shape(r.corner, rect, all.slant);
    layers::area(ctx, Id::unique(("nav_corner_column", r.id.as_str())), Layer::Primary)
        .fixed_pos(rect.min)
        .sense(Sense::hover())
        .show(ctx, |ui| {
            ui.set_min_size(rect.size());
            let line = edge(theme, r);
            // Its edge goes on into its section's ([`paint_sections`]) with no notch where they turn.
            let turn = shape[1] + Vec2::new(inward(r.corner).x * line.width, 0.0);
            let along = std::iter::once(turn).chain(shape[1..].iter().copied()).collect();
            ui.painter().add(Shape::convex_polygon(shape, shades(theme, r).column(), Stroke::NONE));
            if let Some((_, at)) = p.spots.iter().find(|(s, _)| *s == rb::Slot::Names) {
                // The question mark's part, its slanted end included, a step darker (13.33).
                let end = if r.corner.top() { rect.with_min_y(at.top()) } else { rect.with_max_y(at.bottom()) };
                ui.painter().add(Shape::convex_polygon(column_shape(r.corner, end, all.slant), shades(theme, r).end(), Stroke::NONE));
            }
            ui.painter().add(Shape::line(along, line));
            // The question mark in the menu's moving colours (13.34), read on its own darker part.
            let call = lit_word(ctx, theme, attack_pulse, shades(theme, r).end());
            rb::column(ui, theme, r, &p.spots, rect, all.show, here, call)
        })
        .inner
}

/// One corner: its triangle, icon and word, its click area (`cell`, its own with the words level),
/// its hint and its screen-reader name. Whether it was clicked, and its keyboard stop. `lit`: the lit
/// word's colour ([`lit_word`]) when this corner's realm is the one you are in, or its chat is open. `chat`:
/// what the chat button says and shows, where this corner is it (13.38): its icon, its words, its hint and
/// the dot of a conversation unread; `box_top`, where the chat box it opened starts.
#[allow(clippy::too_many_arguments)]
fn corner(ctx: &egui::Context, theme: &Theme, menu: &Menu, r: &NavRealm, cell: Rect, lit: Option<Color32>, chat: Option<&Shown>, box_top: Option<f32>) -> (bool, egui::Response) {
    let word = corner_word(menu, r);
    let face = Face {
        id: &r.id,
        corner: r.corner,
        style: menu.file.realms.label_style,
        shades: shades(theme, r),
        word,
        icon: corner_icon(menu, r),
        dot: chat.is_some_and(|c| c.chats > 0),
        name: chat.map_or(word, |c| c.label.as_str()),
        // What it opens: its own page (13.22), or its table of contents.
        hint: chat.map_or_else(|| rb::hint(menu, r), |c| c.hint),
        hint_above: box_top,
    };
    button(ctx, theme, &face, cell, lit, None)
}

/// A corner's button, a realm's or a page's own ([`page_corner`]), `cell` its click area with the words level. `ground`: the
/// section it stands on and where that one's edge starts, for a corner with no bar under it. Whether it was clicked, and its
/// keyboard stop.
fn button(ctx: &egui::Context, theme: &Theme, b: &Face, cell: Rect, lit: Option<Color32>, ground: Option<([Pos2; 4], Pos2)>) -> (bool, egui::Response) {
    let (style, name, hint) = (b.style, b.name, b.hint);
    let screen = ctx.content_rect();
    let s = side(ctx, theme, style);
    // The hint opens beside a slanted corner, whose triangle reaches past the bar.
    let clear = if style == LabelStyle::Diagonal { cell.width() + SLOPE_GAP } else { 0.0 };
    let (mut at, pivot) = hint_spot(ctx, theme, cell.translate(Vec2::new(inward(b.corner).x * clear, 0.0)));
    if let Some(top) = b.hint_above {
        at.y = at.y.min(top - SLOPE_GAP);
    }
    let area = layers::area(ctx, Id::unique(("nav_corner", b.id)), Layer::Primary)
        .fixed_pos(cell.min)
        // The Area's own response senses hover only (an Area's default, a click, would be a nameless
        // Tab stop of its own, as the notices bell's was: escape_menu's a11y walk).
        .sense(Sense::hover())
        .show(ctx, |ui| {
            ui.set_min_size(cell.size());
            let parts: Vec<Rect> = match style {
                LabelStyle::Level => vec![cell],
                LabelStyle::Diagonal => steps(screen, b.corner, s),
            };
            let id = |k: usize| Id::unique(("nav_corner_part", b.id, k));
            // The first part is the corner's one keyboard stop, named; the rest only take the pointer.
            let stop = em::named(ui.interact(parts[0], id(0), Sense::click()), true, Some(lit.is_some()), name).hint_at(at, pivot, hint);
            let (mut hovered, mut clicked, focused) = (stop.hovered(), stop.clicked(), stop.has_focus());
            for (k, part) in parts.iter().enumerate().skip(1) {
                let resp = ui.interact(*part, id(k), Sense::CLICK).hint_at(at, pivot, hint);
                hovered |= resp.hovered();
                clicked |= resp.clicked();
            }
            if let Some((section, start)) = ground {
                let p = ui.painter().with_clip_rect(screen);
                p.add(Shape::convex_polygon(section.to_vec(), b.shades.deep, Stroke::NONE));
                p.add(Shape::line(vec![start, section[2], section[1]], Stroke::new(theme.nav_active_border_width, b.shades.middle)));
            }
            paint(ui.painter(), theme, b, screen, s, cell, lit, hovered || focused, focused);
            (clicked, stop)
        });
    area.inner
}

/// A corner's button: whose it is, where it stands, its shades; its word, its icon's name, and whether the unread dot stands
/// at its word; its name for a screen reader and its hint by key.
struct Face<'a> {
    id: &'a str,
    corner: Corner,
    style: LabelStyle,
    shades: RealmShades,
    word: &'a str,
    icon: &'a str,
    dot: bool,
    name: &'a str,
    hint: &'a str,
    /// The hint stands above this height: the chat box's top while it is open, or the hint of the corner just
    /// pressed lay over the line the person is about to write in (BUG-NEW-21).
    hint_above: Option<f32>,
}

/// A CORNER OF A PAGE THAT HAS FOUR OF ITS OWN (13.41: "Edit look"'s Face, Body, Hair and Clothes, showroom/edit.rs), where
/// the app's own are away: the same button on the same section, in place of a realm's.
pub struct PageCorner<'a> {
    pub id: &'a str,
    pub corner: Corner,
    pub shades: RealmShades,
    pub word: &'a str,
    pub icon: &'a str,
    pub hint: &'a str,
    /// The inner side of the panel it has open along the window's side, where its edge starts; None while it is shut.
    pub open: Option<f32>,
}

/// Where `c` stands: its button's click area, and how far it reaches along the window, its slanted end with it.
pub fn page_corner_at(ctx: &egui::Context, theme: &Theme, c: &PageCorner) -> (Rect, f32) {
    let s = side(ctx, theme, LabelStyle::Level);
    let size = word_size(ctx, theme, c.word, is_round(c.icon, LabelStyle::Level));
    let at = cell(ctx.content_rect(), c.corner, LabelStyle::Level, s, size);
    (at, at.width() + s)
}

/// Draw `c`; lit while it has its panel open. Whether it was pressed.
pub fn page_corner(ctx: &egui::Context, theme: &Theme, c: &PageCorner) -> bool {
    let (at, reach) = page_corner_at(ctx, theme, c);
    let section = section(ctx.content_rect(), c.corner, at.height(), reach - at.height());
    let start = c.open.map_or(section[3], |x| Pos2::new(x, section[3].y));
    let face = Face { id: c.id, corner: c.corner, style: LabelStyle::Level, shades: c.shades, word: c.word, icon: c.icon, dot: false, name: c.word, hint: c.hint, hint_above: None };
    let lit = c.open.map(|_| lit_word(ctx, theme, false, c.shades.deep));
    button(ctx, theme, &face, at, lit, Some((section, start))).0
}

/// Paint one corner. `lit`: the lit word's colour while its realm is the one you are in; `hover`:
/// under the pointer or holding the keyboard; `focused` adds the keyboard ring round the
/// triangle.
#[allow(clippy::too_many_arguments)]
fn paint(p: &egui::Painter, theme: &Theme, face: &Face, screen: Rect, s: f32, cell: Rect, lit: Option<Color32>, hover: bool, focused: bool) {
    let (style, shades) = (face.style, face.shades);
    if hover && style == LabelStyle::Level {
        p.rect_filled(cell, 0.0, shades.under());
    }
    let tri = paint_triangle(p, theme, face, screen, s, lit.is_some(), hover, focused);
    if hover && !focused && style == LabelStyle::Level {
        // Under the pointer, with the words level: the hover outline round its word's cell too, as
        // round the triangle (the hover tokens, 2026-12-17).
        p.rect_stroke(cell, 0.0, theme.hover_stroke_on(shades.under()), egui::StrokeKind::Inside);
    }
    let d = inward(face.corner);
    let corner = tri[0];
    let words = face.word;
    match style {
        LabelStyle::Level => {
            let colour = match lit {
                Some(word) if hover => readable(word, theme.realm_ink_on(shades.under()), shades.under()),
                Some(word) => word,
                None if hover => theme.realm_ink_on(shades.under()),
                None => theme.realm_quiet_on(shades.deep),
            };
            let g = p.layout_no_wrap(words.to_string(), font(theme), colour);
            let x_off = word_offset(s, WordSize { w: g.size().x, h: g.size().y, round: is_round(face.icon, style) });
            let cy = corner.y + d.y * s * 0.5;
            let x = if face.corner.left() { corner.x + x_off } else { corner.x - x_off - g.size().x };
            let at = Pos2::new(x, cy - g.size().y * 0.5);
            let size = g.size();
            p.galley(at, g, colour);
            if lit.is_some() {
                // The realm you are in, said without colour too: its word underlined.
                p.hline(at.x..=at.x + size.x, at.y + size.y + 1.0, Stroke::new(2.0, shades.bright));
            }
            if face.dot {
                chat_button::paint_dot(p, theme, at + Vec2::new(-3.0, 3.0), 4.5, if hover { shades.under() } else { shades.deep });
            }
        }
        LabelStyle::Diagonal => {
            let ink = theme.realm_ink_on(shades.bright);
            let g = p.layout_no_wrap(words.to_string(), font(theme), ink);
            // Along the slope, its far edge SLOPE_GAP inside it: the centre's distance from the
            // corner along the diagonal is the slope's (s / sqrt 2) less half the word's height.
            let along = s / std::f32::consts::SQRT_2 - g.size().y * 0.5 - SLOPE_GAP;
            let centre = corner + d * (along / std::f32::consts::SQRT_2);
            // Read from the lower end of the slope to the upper: up and right on the top-left and
            // bottom-right corners, down and right on the other two.
            let angle = if face.corner.top() == face.corner.left() { -std::f32::consts::FRAC_PI_4 } else { std::f32::consts::FRAC_PI_4 };
            let pos = centre - g.size() * 0.5;
            let shape = egui::epaint::TextShape::new(pos, g, ink).with_angle_and_anchor(angle, Align2::CENTER_CENTER);
            p.add(shape);
            if let Some(word) = lit {
                // The realm you are in, said without colour too: an edge along its slope, in the lit
                // word's colour (the words themselves keep their ink on the triangle).
                p.line_segment([tri[1], tri[2]], Stroke::new(3.0, word));
            }
        }
    }
}

/// Paint a corner's triangle, the brightest of its realm's shades, and its icon in the very corner, well
/// inside the slope; the keyboard ring round it while `focused`, the hover outline while only `hover`
/// (under the pointer). `here`: its realm is the one you are in. Its three points: the corner, then the ends
/// of its two sides. A round picture stands whole in the corner in its place ([`ROUND_ROOM`]).
#[allow(clippy::too_many_arguments)]
fn paint_triangle(p: &egui::Painter, theme: &Theme, b: &Face, screen: Rect, s: f32, here: bool, hover: bool, focused: bool) -> [Pos2; 3] {
    let (shades, icon, style) = (b.shades, b.icon, b.style);
    let fill = shades.bright;
    let tri = triangle(screen, b.corner, s);
    let d = inward(b.corner);
    if is_round(icon, style) {
        let at = Rect::from_two_pos(tri[0] + d * ROUND_ROOM, tri[0] + d * (s - ROUND_ROOM));
        if let Some(icon) = crate::gui::widgets::icons::named(icon) {
            icon.paint_as(p, at, theme.realm_ink_on(shades.deep), here);
        }
        if focused {
            p.circle_stroke(at.center(), at.width() * 0.5 + 1.0, theme.focus_stroke_on(shades.under()));
        }
        return tri;
    }
    p.add(Shape::convex_polygon(tri.to_vec(), fill, Stroke::NONE));
    if focused {
        p.add(Shape::closed_line(tri.to_vec(), theme.focus_stroke_on(fill)));
    } else if hover {
        p.add(Shape::closed_line(tri.to_vec(), theme.hover_stroke_on(fill)));
    }
    let side = match style {
        LabelStyle::Level => theme.nav_icon_size.min(s * 0.4),
        LabelStyle::Diagonal => (theme.nav_icon_size * 1.2).min(s * 0.25),
    };
    let off = s * 0.07;
    let near = tri[0] + Vec2::new(d.x * off, d.y * off);
    let ir = Rect::from_two_pos(near, near + Vec2::new(d.x * side, d.y * side));
    if let Some(icon) = crate::gui::widgets::icons::named(icon) {
        icon.paint_as(p, ir, theme.realm_ink_on(fill), here);
    }
    tri
}

/// The words a screen reader and the Menu use for the realm view's note line.
pub fn view_note(r: &NavRealm) -> String {
    tf("realm.view_note", &[("realm", &t_dyn(&r.label))])
}

#[cfg(test)]
#[path = "corners_tests.rs"]
mod tests;
