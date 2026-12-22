//! THE FOUR CORNERS (docs/design/navigation-redesign.md 13.5 to 13.8; rung 1, 2026-12-14): the
//! operator's Life, System, Play and Society, each in a corner of a computer's window in its own
//! colour, from his words of 2026-12-12: "The white area is what changes. The spots at the corners
//! would stay consistent for what they're for. Instead of squares we could have the buttons at right
//! angles at the corners icon in the very corner".
//!
//! `[◤ Life] [Back][Forward] [= Menu] H · Parent · Page /    \WIP\ [System ◥]`
//! `                         (the page)                                       `
//! `[◣ Play] \                                              /chat/ [Society ◢]`
//!
//! - **A choice of the top bar** (prefs.rs `TopBar::Corners`, a computer's only): the one-row bar
//!   (bar.rs) runs between the top two corners, and a bar along the bottom holds the bottom two, the
//!   chat button just inside Society's (13.1: the bell beside chat; the bell became the chat button on
//!   2026-12-18, 13.17, gui/chat_box.rs). The bottom bar's middle is kept
//!   free: in the world it will hold the game's hotkeys (13.1). Nothing is drawn in the world or on
//!   the title screen yet (rungs 4 and 6).
//! - **A corner opens its realm's own page** (13.22, 2026-12-21, the operator: "Instead of clicking on
//!   life and going to a submenu, just go to the life page with its data and what not"): the file's
//!   `page` for the realm (Life's Profile, System's Settings, Play's Avatar, Society's Humanity;
//!   realm_buttons.rs `opens`). **Every page of the realm is a button in its section** after its
//!   word, in the file's order ([`corner`], realm_buttons.rs `rows`; "Let's add all the buttons for
//!   the four corners menus to their respective spot"), in up to the file's `realms.rows_up_to` rows,
//!   the icons alone where the names do not fit, then More for what does not fit at all, which opens
//!   the realm's table of contents: the Menu page holding that realm alone, its groups and their pages
//!   A to Z in the language shown ([`sorted`]). A section is as many rows tall as its buttons take,
//!   and a bar as tall as its taller section ([`layout`]). With the slanted words a corner opens its
//!   table of contents, or its one page. The Menu button still opens every page, grouped by realm
//!   while the corners are chosen (mod.rs).
//! - **Each corner holds its part of a bar, its section** ([`section`], 13.11, the operator's words of
//!   2026-12-14: "What if we got rid of the full line and instead added slanted end caps to the
//!   life/play/etc. sections"): edged in its realm's colour along the bar's inner side, then up (or
//!   down) to the window's edge at 45 degrees. The top-left one holds the top bar's buttons and its
//!   Back and Forward after its buttons and ends just after Forward; the other three end at the last of
//!   their buttons. Each is as many rows tall as its buttons take, its slant as long as it is tall. The
//!   bars between the sections are the page's own colour, with no line across them.
//! - **A band on each corner's slanted end** ([`sliver`]): the unfinished-software warning as a
//!   yellow WIP band on the top-right one (wip_badge.rs) instead of the strip along the bottom; the
//!   chat button on a light cyan band on the bottom-right one ([`chat_band`], 13.12: "the bell could
//!   be in a slanted sliver like the WIP badge"; the bell's band holds the chat button since 13.17); the date and time on a light pink band on the
//!   top-left one, just after the breadcrumb (clock.rs, 13.14: "Let's do the clock on life"); and a
//!   door straight into the world on a light pear band on the bottom-left one (door.rs, 13.14: "I like
//!   the idea of the door for immediate entry on the sliver").
//! - **White words and icons on every corner** ([`ink`], 13.12: "Let's do white text on all text by
//!   default"), the realm colours dark enough to hold them; the two bands keep dark ink, which is what
//!   reads on yellow and light cyan.
//! - **The window takes the lit realm's colour at its edges** ([`vignette`], 13.12: "add a vignette
//!   to the interior window area of the color of the page"; 13.13: "that vignette should be into those
//!   black bar spots so the window looks fuller. The vignette should adjust to fit the corner widget
//!   shape/size"): a colour bleed from the window's edges and from the edges of every corner's
//!   section, band and triangle ([`frame_shapes`]), never over them, so it reaches into the bars
//!   between the sections and runs along each corner's border. The first of the designs 13.12 plans;
//!   its strength and depth are the theme's.
//! - **The realm you are in** ([`Menu::realm_of`] the page on screen, or the realm the Menu shows) has
//!   its corner in full colour with its word underlined and in the menu's channeling colour (the RGB
//!   cycle by default, [`lit_word`], 13.12); the other corners are their colour dimmed toward the
//!   bar's. Every section's edge is its realm's full colour at the theme's active width, lit or not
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
//! the chat button's band `realm_chat`, the page's tint `realm_area_alpha` and `realm_area_depth`. A corner's
//! icon and its slanted word are the theme's `realm_ink` ([`ink`]); a band's ink is whichever of the
//! light or dark text colour stands out more on it ([`ink_on`]).
//!
//! COST (13.8's budget, under 0.1 ms a frame): the corners' layout worked out once a pass ([`layout`]:
//! every button's words measured, which egui keeps laid out between frames, and two dozen ways each
//! bar's corners could share it), one bottom panel and four Areas, each one filled
//! triangle, one icon of a few strokes and one word whose layout egui keeps between frames, four
//! sections of four points and an edge of three, two bands, and the tint (one mesh along the window's
//! edges, its cells half its depth across, the few beside a corner cut round it: about 400 points and
//! 500 triangles at the shipped depth on the TV), on frames the app draws anyway (a computer draws every frame, so the lit word's colour
//! cycle asks for none). Nothing animates and nothing asks for a repaint, so an idle app stays idle;
//! no file is read per frame. corners_tests.rs measures it headless and holds the idle frame to no
//! repaint request.

use std::sync::Arc;

use egui::{Align2, Color32, FontId, Frame, Id, Painter, Pos2, Rect, Sense, Shape, Stroke, Vec2};
use humanity_core::i18n::{t_dyn, tf};

use super::prefs;
use super::realm_buttons as rb;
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
pub(super) const DIM: f32 = 0.45;
/// Inside a band, beside what stands on it (the chat button's band; the WIP band has its own, wip_badge.rs).
const BAND_PAD: f32 = 4.0;
/// The vignette's paint-only layer, by egui id.
const VIGNETTE_ID: &str = "nav_realm_vignette";
/// Where [`draw`] keeps the breadcrumb's end for [`tint`], with the pass it was drawn in.
const TINT_KEY: &str = "nav_realm_tint_end";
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
    lit(&menu, state).and_then(|i| menu.realms.get(i)).map(|r| colour(theme, r))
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

/// Each row's height in a corner's section: the one-row top bar's.
pub fn row_height(ctx: &egui::Context, theme: &Theme) -> f32 {
    em::primary_height(ctx, theme)
}

/// Where one realm's corner and its buttons stand this pass (13.22).
#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
    /// Its corner alone ([`own_cell`]): its triangle and word, one row at the window's edge.
    pub own: Rect,
    /// How its buttons stand and where (realm_buttons.rs `in_section`): between its corner and its
    /// section's slanted end, their rows top to bottom from the window's edge.
    pub buttons: Option<(rb::Block, Rect)>,
    /// How many rows its section is tall (1 without buttons).
    pub rows: usize,
    /// Its corner and its buttons together, and [`WORD_GAP`] after them: the room the bars keep free,
    /// and how far its section reaches.
    pub cell: Rect,
}

/// Every realm's [`Placed`] this pass, in the file's order, and how many rows tall each bar is.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Layout {
    pub placed: Vec<Placed>,
    pub top_rows: usize,
    pub bottom_rows: usize,
}

/// The corners' layout this pass (13.22): each bar's two corners share its width (realm_buttons.rs
/// `share`), so each one's buttons are known only with the other's. Worked out once a pass and kept
/// for the pass's other callers (the bars, the bands, the tint); a new pass, window, menu or size
/// works it out again, so nothing is reused across frames.
pub fn layout(ctx: &egui::Context, theme: &Theme, menu: &Menu) -> Arc<Layout> {
    type Key = (u64, usize, Rect, u32, u32, crate::gui::NavDisplayMode);
    let screen = ctx.content_rect();
    let h = row_height(ctx, theme);
    let badge = if super::wip_badge::shown() { super::wip_badge::width(ctx, theme) } else { 0.0 };
    let key: Key = (ctx.cumulative_pass_nr(), menu as *const Menu as usize, screen, h.to_bits(), badge.to_bits(), rb::display(ctx));
    if let Some((k, l)) = ctx.data(|d| d.get_temp::<(Key, Arc<Layout>)>(Id::unique(LAYOUT_KEY))) {
        if k == key {
            return l;
        }
    }
    let l = Arc::new(work_out(ctx, theme, menu, screen, h, badge));
    ctx.data_mut(|d| d.insert_temp(Id::unique(LAYOUT_KEY), (key, l.clone())));
    l
}

/// [`layout`], worked out: each bar's free width (the window less each corner's own cell, the slant
/// at the most rows, the band on its end and Life's Back and Forward, and a row's height between the
/// two), shared by its corners' buttons.
fn work_out(ctx: &egui::Context, theme: &Theme, menu: &Menu, screen: Rect, h: f32, badge: f32) -> Layout {
    let up = menu.file.realms.rows_up_to.max(1);
    let owns: Vec<Rect> = menu.realms.iter().map(|r| own_cell(ctx, theme, menu, r)).collect();
    let widths: Vec<Option<rb::Widths>> = menu.realms.iter().map(|r| rb::in_section(menu, r).map(|p| rb::widths(ctx, theme, menu, r, &p))).collect();
    let mut blocks: Vec<Option<rb::Block>> = vec![None; menu.realms.len()];
    for (left, right) in [(Corner::TopLeft, Corner::TopRight), (Corner::BottomLeft, Corner::BottomRight)] {
        let at = |c: Corner| menu.realms.iter().position(|r| r.corner == c);
        let (a, b) = (at(left), at(right));
        let fixed = |i: Option<usize>| {
            i.map_or(0.0, |i| {
                let slant = if widths[i].is_some() { h * up as f32 } else { h };
                let end = match menu.realms[i].corner {
                    Corner::TopLeft => super::bar::arrows_width(ctx, theme),
                    Corner::TopRight => badge,
                    Corner::BottomLeft | Corner::BottomRight => icon_band_width(ctx, theme),
                };
                owns[i].width() + WORD_GAP + slant + end
            })
        };
        let free = screen.width() - fixed(a) - fixed(b) - h;
        // The top bar keeps the clock's room while it can (13.14).
        let clock = if left.top() { super::clock::width(ctx, theme) } else { 0.0 };
        let (x, y) = rb::share(a.and_then(|i| widths[i].as_ref()), b.and_then(|i| widths[i].as_ref()), free, clock, up);
        for (i, block) in [(a, x), (b, y)] {
            if let Some(i) = i {
                blocks[i] = block;
            }
        }
    }
    let placed: Vec<Placed> = menu
        .realms
        .iter()
        .zip(owns)
        .zip(blocks)
        .map(|((r, own), block)| {
            let Some(block) = block else {
                return Placed { own, buttons: None, rows: 1, cell: own };
            };
            let rows = block.rows.len().max(1);
            let tall = rows as f32 * h;
            let (top, bottom) = if r.corner.top() { (screen.top(), screen.top() + tall) } else { (screen.bottom() - tall, screen.bottom()) };
            let (rect, cell) = if r.corner.left() {
                (
                    Rect::from_x_y_ranges(own.right()..=own.right() + block.width, top..=bottom),
                    Rect::from_x_y_ranges(own.left()..=own.right() + block.width + WORD_GAP, top..=bottom),
                )
            } else {
                (
                    Rect::from_x_y_ranges(own.left() - block.width..=own.left(), top..=bottom),
                    Rect::from_x_y_ranges(own.left() - block.width - WORD_GAP..=own.right(), top..=bottom),
                )
            };
            Placed { own, buttons: Some((block, rect)), rows, cell }
        })
        .collect();
    let rows_of = |top: bool| menu.realms.iter().zip(&placed).filter(|(r, _)| r.corner.top() == top).map(|(_, p)| p.rows).max().unwrap_or(1);
    let (top_rows, bottom_rows) = (rows_of(true), rows_of(false));
    Layout { placed, top_rows, bottom_rows }
}

/// Each realm's cell this frame, in the file's order ([`layout`]).
fn cells(ctx: &egui::Context, theme: &Theme, menu: &Menu) -> Vec<Rect> {
    layout(ctx, theme, menu).placed.iter().map(|p| p.cell).collect()
}

/// One realm's corner alone ([`cell`], its word measured): its click area with the words level.
fn own_cell(ctx: &egui::Context, theme: &Theme, menu: &Menu, r: &NavRealm) -> Rect {
    let style = menu.file.realms.label_style;
    cell(ctx.content_rect(), r.corner, style, side(ctx, theme, style), word_size(ctx, theme, t_dyn(&r.label)))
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

/// The top bar's height: its taller section's rows ([`layout`]).
pub fn top_height(ctx: &egui::Context, theme: &Theme) -> f32 {
    let menu = navigation::menu();
    layout(ctx, theme, &menu).top_rows as f32 * row_height(ctx, theme)
}

/// The bottom bar's height: its taller section's rows ([`layout`]).
pub fn bottom_height(ctx: &egui::Context, theme: &Theme) -> f32 {
    let menu = navigation::menu();
    layout(ctx, theme, &menu).bottom_rows as f32 * row_height(ctx, theme)
}

/// The height of the section in corner `c`: its rows ([`layout`]), one where no realm holds it.
pub fn section_height(ctx: &egui::Context, theme: &Theme, menu: &Menu, c: Corner) -> f32 {
    let l = layout(ctx, theme, menu);
    let rows = menu.realms.iter().zip(&l.placed).find(|(r, _)| r.corner == c).map_or(1, |(_, p)| p.rows);
    rows as f32 * row_height(ctx, theme)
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
/// clock on the top-left corner's section (clock.rs), the WIP badge on the top-right one
/// (wip_badge.rs), the door on the bottom-left one (door.rs) and the chat button on the bottom-right
/// one ([`chat_band`]). Its points in the order of
/// [`section`]'s: the slant's window end, the band's, then the band's and the slant's inner ends.
pub fn sliver(section: &[Pos2; 4], c: Corner, w: f32) -> [Pos2; 4] {
    let out = Vec2::new(inward(c).x * w, 0.0);
    [section[1], section[1] + out, section[2] + out, section[2]]
}

/// How far a corner's section reaches from its side of the window: its cell, and further where the bar
/// holds more of it: the top-left one holds the top bar's contents up to `top_left_end` (the end of
/// the breadcrumb, bar.rs). Each corner's band stands outside its slanted end ([`sliver`]).
fn reach(screen: Rect, c: Corner, cell: Rect, top_left_end: f32) -> f32 {
    match c {
        Corner::TopLeft => cell.width().max(top_left_end - screen.left()),
        Corner::TopRight | Corner::BottomLeft | Corner::BottomRight => cell.width(),
    }
}

/// Where the top-right corner's section meets the window's top edge, the WIP badge on its slanted end
/// included while it shows: the top bar's contents keep left of it (bar.rs). Its slant is as long as
/// the section is tall.
pub fn top_right_start(ctx: &egui::Context, theme: &Theme, menu: &Menu) -> f32 {
    let screen = ctx.content_rect();
    let (_, room) = top_insets(ctx, theme, menu);
    let badge = if super::wip_badge::shown() { super::wip_badge::width(ctx, theme) } else { 0.0 };
    screen.right() - room - section_height(ctx, theme, menu, Corner::TopRight) - badge
}

/// A section's edge: its realm's full colour at the theme's active width, lit or not (13.13, the
/// operator: "The corner widgets should all have active borders where the vignette runs along"; and
/// "In a couple shots the play button has no border just showing the text", the dimmed edge of 13.11
/// all but lost on the bar).
fn edge(theme: &Theme, r: &NavRealm) -> Stroke {
    Stroke::new(theme.nav_active_border_width, colour(theme, r))
}

/// The ink on every corner, its icon and its slanted words: the theme's `realm_ink`, white (13.12, the
/// operator: "Let's do white text on all text by default so they're all consistent looking"), its own
/// token since 2026-12-17 so a light theme's dark `text_strong` never lands on a realm colour. The
/// realm colours are chosen dark enough to hold it (corners_tests.rs holds them to 4.5 to 1). The
/// bands keep the ink that stands out on them ([`ink_on`]): white cannot be read on yellow or light
/// cyan.
pub fn ink(theme: &Theme) -> Color32 {
    theme.realm_ink()
}

/// The lit corner's word (13.12, the operator: "The active page text and/or icon could also do the
/// animated RGB effect"): the menu's channeling colour, the one the two rows' active button takes
/// (escape_menu.rs `channeling_color`: the RGB cycle by default; the theme's active border animation
/// and its animations switch decide, white when it is solid or off), lifted toward white until it
/// reads at 4.5 to 1 on the section. A computer draws every frame, so the cycle moves with no frame
/// asked for; the icon stays white on its triangle, where a cycling colour would not read.
pub fn lit_word(ctx: &egui::Context, theme: &Theme, attack_pulse: bool) -> Color32 {
    let c = em::channeling_color(theme, em::menu_time(ctx, attack_pulse), attack_pulse, theme.text_strong());
    readable(c, theme.text_strong(), theme.bg_card())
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
        Stroke::new(theme.border_width, fill).into()
    };
    Shape::convex_polygon(band.to_vec(), fill, edge)
}

/// The chat button's band (13.12, the operator: "the bell could be in a slanted sliver like the WIP
/// badge"; the bell became the chat button on 2026-12-18, 13.17): along the outside of the
/// bottom-right corner's slanted end, wide enough for the button's square to stand inside its slant.
/// None while no realm holds that corner.
pub fn chat_band(ctx: &egui::Context, theme: &Theme) -> Option<[Pos2; 4]> {
    let menu = navigation::menu();
    let screen = ctx.content_rect();
    let (r, cell) = menu.realms.iter().zip(cells(ctx, theme, &menu)).find(|(r, _)| r.corner == Corner::BottomRight)?;
    let s = section(screen, r.corner, section_height(ctx, theme, &menu, r.corner), cell.width());
    Some(sliver(&s, r.corner, icon_band_width(ctx, theme)))
}

/// The width along the bar of a band holding one icon the size of the top bar's corner buttons (the
/// chat button's, the door's): a square stands inside a 45-degree band the bar's height tall when the band is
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
/// `top_left_end`: the top bar's breadcrumb's end ([`reach`]).
fn vignette(ctx: &egui::Context, theme: &Theme, state: &GuiState, top_left_end: f32) {
    let (alpha, depth) = (theme.realm_area_alpha.clamp(0.0, 1.0), theme.realm_area_depth.clamp(0.0, 0.5));
    if alpha <= 0.0 || depth <= 0.0 {
        return;
    }
    let menu = navigation::menu();
    let screen = ctx.content_rect();
    let chat_box = crate::gui::chat_box::rect(ctx, theme, state);
    let painter = layers::painter(ctx, Id::unique(VIGNETTE_ID), Layer::Page);
    if let Some(r) = lit(&menu, state).and_then(|i| menu.realms.get(i)) {
        let mut shapes = frame_shapes(ctx, theme, &menu, top_left_end);
        shapes.extend(chat_box.map(|b| vec![b.left_top(), b.right_top(), b.right_bottom(), b.left_bottom()]));
        let mesh = vignette_mesh(screen, &shapes, colour(theme, r), alpha, screen.width().min(screen.height()) * depth);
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
    menu.realm_of(GuiPage::Chat, "").and_then(|i| menu.realms.get(i)).map(|r| colour(theme, r))
}

/// What the corners stand on this frame, each a convex shape the tint keeps off and runs along
/// (13.13): every corner's section, the bands on their slanted ends (the clock, the WIP badge, the
/// door, the chat button), and every slanted corner's triangle, which reaches over the page's corner (a
/// level one's is inside its section).
fn frame_shapes(ctx: &egui::Context, theme: &Theme, menu: &Menu, top_left_end: f32) -> Vec<Vec<Pos2>> {
    let screen = ctx.content_rect();
    let side = side(ctx, theme, menu.file.realms.label_style);
    let mut out = Vec::new();
    for (r, s) in sections(ctx, theme, menu, top_left_end) {
        match r.corner {
            Corner::TopLeft if super::clock::fits(ctx, theme, menu, top_left_end) => out.push(super::clock::band(ctx, theme, &s).to_vec()),
            Corner::TopRight if super::wip_badge::shown() => out.push(super::wip_badge::band(ctx, theme, &s).to_vec()),
            Corner::BottomLeft => out.push(super::door::band(ctx, theme, &s).to_vec()),
            _ => {}
        }
        out.push(s.to_vec());
        // A level corner's triangle lies inside its section: nothing more to keep off or cut round.
        if menu.file.realms.label_style == LabelStyle::Diagonal {
            out.push(triangle(screen, r.corner, side).to_vec());
        }
    }
    out.extend(chat_band(ctx, theme).map(|b| b.to_vec()));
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

/// Every corner's section this frame with its realm: in its bar (the top one or the bottom), as many
/// rows tall as its buttons take ([`layout`]), as far along it as [`reach`] says. `top_left_end`:
/// where the top bar's contents in it end (just after Forward).
fn sections<'m>(ctx: &egui::Context, theme: &Theme, menu: &'m Menu, top_left_end: f32) -> Vec<(&'m NavRealm, [Pos2; 4])> {
    let screen = ctx.content_rect();
    let h = row_height(ctx, theme);
    let l = layout(ctx, theme, menu);
    menu.realms.iter().zip(&l.placed).map(|(r, p)| (r, section(screen, r.corner, p.rows as f32 * h, reach(screen, r.corner, p.cell, top_left_end)))).collect()
}

/// The sections of the corners in one bar (the top one, or the bottom), painted on that bar's painter
/// `p`: their fills at `under` (a shape the bar kept before drawing on itself, so what it draws stands
/// on them), their edges over everything. `top_left_end`: the top bar's breadcrumb's end ([`reach`]).
/// Returns each painted section with its corner: the bands stand on their slanted ends (the clock
/// and the WIP badge in the top bar, bar.rs; the door in the bottom one, [`bottom_bar`]).
pub fn paint_sections(ctx: &egui::Context, theme: &Theme, p: &Painter, under: egui::layers::ShapeIdx, top: bool, top_left_end: f32) -> Vec<(Corner, [Pos2; 4])> {
    let menu = navigation::menu();
    let mut fills = Vec::new();
    let mut painted = Vec::new();
    for (r, s) in sections(ctx, theme, &menu, top_left_end) {
        if r.corner.top() != top {
            continue;
        }
        fills.push(Shape::convex_polygon(s.to_vec(), theme.bg_card(), Stroke::NONE));
        p.add(Shape::line(vec![s[3], s[2], s[1]], edge(theme, r)));
        painted.push((r.corner, s));
    }
    p.set(under, Shape::Vec(fills));
    painted
}

/// Where the chat button stands while the corners show: on its band at the end of Society's corner
/// (the bottom-right one, [`chat_band`]), centred in it, the size of the top bar's corner buttons.
pub fn chat_rect(ctx: &egui::Context, theme: &Theme) -> Rect {
    let screen = ctx.content_rect();
    let size = em::corner_size(ctx, theme);
    let centre = chat_band(ctx, theme).map_or(screen.right_bottom() - Vec2::splat(size), |b| band_rect(&b).center());
    Rect::from_center_size(centre, Vec2::splat(size))
}

/// The realm lit this frame: the one the Menu shows, on the Menu page; else the page on screen's.
pub fn lit(menu: &Menu, state: &GuiState) -> Option<usize> {
    if state.shell.active_page == GuiPage::Menu {
        return state.shell.nav.realm.as_deref().and_then(|id| menu.realm_index(id));
    }
    menu.realm_of(state.shell.active_page, &state.shell.active_dev_section)
}

/// A realm's colour, from its token.
pub fn colour(theme: &Theme, r: &NavRealm) -> Color32 {
    navigation::realm_colour_of(&r.colour).map_or(theme.text_muted(), |c| c(theme))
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

/// Draw the top-left corner (Life's), before the top bar's contents: the keyboard reaches the bars in
/// the order they read, left to right, the top bar first (egui's Tab follows the order controls are
/// made in a frame): Life, Back, Forward, the Menu button, the path, the clock, the WIP badge, System,
/// then Play, the door, Society and the chat button (13.6 item 7: the corners named in a fixed order; red
/// before 2026-12-17, when all four came after the door: corners_tests.rs
/// `tab_reads_the_bars_left_to_right`). escape_menu.rs `draw_nav_bar` calls it when [`on`], then
/// bar.rs, then [`draw`].
pub fn draw_first(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    draw_corners(ctx, theme, state, |c| c == Corner::TopLeft);
}

/// Draw the rest of the corners for this frame, after the top bar (bar.rs, kept clear of the top two,
/// [`top_insets`]): System's corner, then the bottom bar between Play's and Society's (the door on
/// Play's section). The chat button after it is gui/chat_box.rs's, at [`chat_rect`]; the tint comes
/// later in the frame ([`tint`]), once the chat box has its place. `top_left_end`: the top bar's
/// breadcrumb's end (bar.rs `draw`), where the top-left corner's section ends, kept for the tint.
pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, top_left_end: Option<f32>) {
    draw_corners(ctx, theme, state, |c| c == Corner::TopRight);
    draw_corners(ctx, theme, state, |c| c == Corner::BottomLeft);
    bottom_bar(ctx, theme, state);
    draw_corners(ctx, theme, state, |c| c == Corner::BottomRight);
    note_drawn(ctx, top_left_end.unwrap_or(0.0));
}

/// Note that the bars were drawn this pass, for [`tint`]: with the breadcrumb's end on a computer, 0
/// on a phone showing the realms (escape_menu.rs `draw_nav_bar`), which has no corners to run round.
pub fn note_drawn(ctx: &egui::Context, top_left_end: f32) {
    // The pass number first: asking for it inside `data_mut` waits for ever on the lock that holds.
    let pass = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| d.insert_temp(Id::unique(TINT_KEY), (pass, top_left_end)));
}

/// The tint for this frame (13.12, 13.13, 13.17), drawn once the chat box has its place: the frame
/// calls it after the box (engine/frame_ui_run.rs), so the tint splits round the box that is drawn,
/// not round where it stood before the update line moved it. Nothing on a frame the bars were not
/// drawn ([`note_drawn`]); on a phone showing the realms, the phone's own ([`phone_vignette`]).
pub fn tint(ctx: &egui::Context, theme: &Theme, state: &GuiState) {
    let pass = ctx.cumulative_pass_nr();
    let Some(end) = ctx.data(|d| d.get_temp::<(u64, f32)>(Id::unique(TINT_KEY))).filter(|(at, _)| *at == pass).map(|(_, e)| e) else {
        return;
    };
    if phone_realms(state) {
        phone_vignette(ctx, theme, state);
    } else {
        vignette(ctx, theme, state, end);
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
    painter.add(Shape::mesh(vignette_mesh(screen, &[bar], colour(theme, r), alpha, screen.width().min(screen.height()) * depth)));
}

/// Draw the corners `which` picks, and do what the one pressed does (realm_buttons.rs `opens`): open
/// its realm's own page, its one page or its table of contents; and what was pressed among a realm's
/// buttons after its corner (drawn right after it, so Tab goes from the corner along them): a page,
/// or More, its table of contents. Only those are
/// measured, and the lit word's colour worked out only when the lit corner is among them: the frame's
/// corners cost what they did when one call drew all four.
fn draw_corners(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, which: impl Fn(Corner) -> bool) {
    let menu = navigation::menu();
    let lit = lit(&menu, state);
    // A top corner's hint opens below the top bar.
    let below = ctx.content_rect().top() + top_height(ctx, theme);
    let here = menu.realm_button(state.shell.active_page, &state.shell.active_dev_section).map(|(_, b)| b.id.clone());
    let placed = layout(ctx, theme, &menu);
    let mut chosen: Option<String> = None;
    let mut page: Option<NavButton> = None;
    for (i, r) in menu.realms.iter().enumerate().filter(|(_, r)| which(r.corner)) {
        let p = &placed.placed[i];
        // Its pages after it in its section (realm_buttons.rs `in_section`), as the layout placed them.
        let row = p.buttons.as_ref().and_then(|(block, rect)| rb::in_section(&menu, r).map(|pages| Row { rect: *rect, pages, block, here: here.as_deref() }));
        let word = (lit == Some(i)).then(|| lit_word(ctx, theme, state.acting.attack_pulse_active));
        let (pressed, stop, picked) = corner(ctx, theme, &menu, r, p.own, row, word, below);
        match picked {
            Some(rb::Pressed::Page(b)) => page = Some(b),
            Some(rb::Pressed::More) => chosen = Some(r.id.clone()),
            None => {}
        }
        // The realm's table of contents closed while the keyboard was in it: what opened it takes the
        // keyboard back, More where its buttons hold it (13.22), else its corner (the Menu button did
        // before the corners lost it, 13.19). Not while the Menu still shows: it sets the flag on
        // every frame the keyboard is in it.
        if state.shell.active_page != GuiPage::Menu && state.shell.nav.realm.as_deref() == Some(r.id.as_str()) && super::take_return_focus(ctx) {
            let more = p.buttons.as_ref().is_some_and(|(b, _)| b.rows.iter().flatten().any(|s| *s == rb::Slot::More));
            if more {
                ctx.memory_mut(|m| m.request_focus(rb::more_id(&r.id)));
            } else {
                stop.request_focus();
            }
        }
        match rb::opens(&menu, r) {
            rb::Opens::Page(b) if pressed => page = Some(b.clone()),
            rb::Opens::Contents if pressed => chosen = Some(r.id.clone()),
            _ => {}
        }
    }
    if let Some(b) = page {
        // As a row of the Menu opens it (a step beside the page you were on; the Menu's own step
        // goes first when a corner is pressed over the Menu).
        super::choose(state, &b);
    } else if let Some(id) = chosen {
        open_realm(state, &id);
    }
}

/// The bar along the bottom: room for the bottom two corners and the chat button, its middle free, the page's
/// own colour but for the two corners' sections ([`paint_sections`]) and the door on Play's
/// (door.rs). Added before the warning strip (gui/bottom_strip.rs), so egui stacks it outermost, at
/// the window's edge.
fn bottom_bar(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let h = bottom_height(ctx, theme);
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
                let under = p.add(Shape::Noop);
                let painted = paint_sections(ctx, theme, &p, under, false, 0.0);
                if let Some((_, s)) = painted.iter().find(|(c, _)| *c == Corner::BottomLeft) {
                    super::door::draw(ui, theme, state, &super::door::band(ctx, theme, s));
                }
            })
    });
}

/// A realm's pages as buttons after its corner (realm_buttons.rs `rows`): where they stand, the
/// pages in the file's order, how they stand ([`layout`]), and the page on screen's id (marked).
struct Row<'a> {
    rect: Rect,
    pages: Vec<&'a NavButton>,
    block: &'a rb::Block,
    here: Option<&'a str>,
}

/// One corner: its triangle, icon and word, its click area (`cell`, its own with the words level),
/// its hint and its screen-reader name, then its pages' buttons (`row`) after it (made right after
/// the corner, so Tab goes from it along them; 13.22). Whether it was clicked, its keyboard stop, and
/// what was pressed among its buttons. `lit`: the lit word's colour ([`lit_word`]) when this
/// corner's realm is the one you are in; `below`: where a top corner's hint opens.
#[allow(clippy::too_many_arguments)]
fn corner(ctx: &egui::Context, theme: &Theme, menu: &Menu, r: &NavRealm, cell: Rect, row: Option<Row>, lit: Option<Color32>, below: f32) -> (bool, egui::Response, Option<rb::Pressed>) {
    let style = menu.file.realms.label_style;
    let screen = ctx.content_rect();
    let s = side(ctx, theme, style);
    let words = t_dyn(&r.label);
    // The corner's hint says what it opens: its own page (13.22), or its table of contents.
    let hint = rb::hint(menu, r);
    let h = row_height(ctx, theme);
    // The Area holds the corner and its row (a right-hand corner's row stands before it).
    let whole = row.as_ref().map_or(cell, |w| cell.union(w.rect));
    let area = layers::area(ctx, Id::unique(("nav_corner", r.id.as_str())), Layer::Primary)
        .fixed_pos(whole.min)
        // The Area's own response senses hover only (an Area's default, a click, would be a nameless
        // Tab stop of its own, as the notices bell's was: escape_menu's a11y walk).
        .sense(Sense::hover())
        .show(ctx, |ui| {
            ui.set_min_size(whole.size());
            let parts: Vec<Rect> = match style {
                LabelStyle::Level => vec![cell],
                LabelStyle::Diagonal => steps(screen, r.corner, s),
            };
            let id = |k: usize| Id::unique(("nav_corner_part", r.id.as_str(), k));
            // The first part is the corner's one keyboard stop, named; the rest only take the pointer.
            let stop = ui.interact(parts[0], id(0), Sense::click());
            let stop = em::named(stop, true, Some(lit.is_some()), words);
            let stop = if r.corner.top() { stop.hint_dyn_below(below, hint) } else { stop.hint_dyn(hint) };
            let (mut hovered, mut clicked, focused) = (stop.hovered(), stop.clicked(), stop.has_focus());
            for (k, part) in parts.iter().enumerate().skip(1) {
                let resp = ui.interact(*part, id(k), Sense::CLICK);
                let resp = if r.corner.top() { resp.hint_dyn_below(below, hint) } else { resp.hint_dyn(hint) };
                hovered |= resp.hovered();
                clicked |= resp.clicked();
            }
            paint(ui.painter(), theme, r, screen, style, s, cell, lit, hovered || focused, focused);
            let picked = row.and_then(|w| rb::rows(ui, theme, r, &w.pages, w.block, w.rect, h, w.here, r.corner.top().then_some(below)));
            (clicked, stop, picked)
        });
    area.inner
}

/// Paint one corner. `lit`: the lit word's colour while its realm is the one you are in; `hover`:
/// under the pointer or holding the keyboard (full colour); `focused` adds the keyboard ring round the
/// triangle.
#[allow(clippy::too_many_arguments)]
fn paint(p: &egui::Painter, theme: &Theme, r: &NavRealm, screen: Rect, style: LabelStyle, s: f32, cell: Rect, lit: Option<Color32>, hover: bool, focused: bool) {
    let full = colour(theme, r);
    if hover && style == LabelStyle::Level {
        p.rect_filled(cell, 0.0, theme.hover_fill());
    }
    let tri = paint_triangle(p, theme, r, screen, style, s, lit.is_some(), hover, focused);
    if hover && !focused && style == LabelStyle::Level {
        // Under the pointer, with the words level: the hover outline round its word's cell too, as
        // round the triangle (the hover tokens, 2026-12-17).
        p.rect_stroke(cell, 0.0, theme.hover_stroke(), egui::StrokeKind::Inside);
    }
    let ink = ink(theme);
    let d = inward(r.corner);
    let corner = tri[0];
    let words = t_dyn(&r.label);
    match style {
        LabelStyle::Level => {
            let colour = match lit {
                Some(word) => word,
                None if hover => theme.text_strong(),
                None => theme.text_secondary(),
            };
            let g = p.layout_no_wrap(words.to_string(), font(theme), colour);
            let x_off = word_offset(s, g.size().y);
            let cy = corner.y + d.y * s * 0.5;
            let x = if r.corner.left() { corner.x + x_off } else { corner.x - x_off - g.size().x };
            let at = Pos2::new(x, cy - g.size().y * 0.5);
            let size = g.size();
            p.galley(at, g, colour);
            if lit.is_some() {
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
            if let Some(word) = lit {
                // The realm you are in, said without colour too: an edge along its slope, in the lit
                // word's colour (the words themselves stay white on the triangle).
                p.line_segment([tri[1], tri[2]], Stroke::new(3.0, word));
            }
        }
    }
}

/// Paint a corner's triangle and its icon in the very corner, well inside the slope: in its realm's
/// full colour while `full` (its realm is the one you are in) or `hover` (under the pointer or holding
/// the keyboard), else dimmed toward the bar; the keyboard ring round it while `focused`, the hover
/// outline while only `hover`. Its three points: the corner, then the ends of its two sides.
#[allow(clippy::too_many_arguments)]
fn paint_triangle(p: &egui::Painter, theme: &Theme, r: &NavRealm, screen: Rect, style: LabelStyle, s: f32, full: bool, hover: bool, focused: bool) -> [Pos2; 3] {
    let colour = colour(theme, r);
    let fill = if full || hover { colour } else { colour.lerp_to_gamma(theme.bg_card(), DIM) };
    let tri = triangle(screen, r.corner, s);
    p.add(Shape::convex_polygon(tri.to_vec(), fill, Stroke::NONE));
    if focused {
        p.add(Shape::closed_line(tri.to_vec(), Stroke::new(2.0, theme.border_focus())));
    } else if hover {
        p.add(Shape::closed_line(tri.to_vec(), theme.hover_stroke_on(fill)));
    }
    let d = inward(r.corner);
    let icon = match style {
        LabelStyle::Level => theme.nav_icon_size.min(s * 0.4),
        LabelStyle::Diagonal => (theme.nav_icon_size * 1.2).min(s * 0.25),
    };
    let off = s * 0.07;
    let near = tri[0] + Vec2::new(d.x * off, d.y * off);
    let ir = Rect::from_two_pos(near, near + Vec2::new(d.x * icon, d.y * icon));
    if let Some(paint_icon) = crate::gui::widgets::icons::named(&r.icon) {
        paint_icon(p, ir, ink(theme));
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
