//! The top menu: TWO ROWS since navigation rung 2 (2026-11-03; docs/design/navigation.md,
//! sections 3, 4.1, 7 and 14).
//!
//! The PRIMARY ROW is the design's eight categories, each a page of its own (Humanity, Play, Chat,
//! the own-life category, Apps, Library, Dev, Settings), with Back and Forward at its left end and
//! the Aa switch, the chat button and help at its right. The SECONDARY ROW under it lists the
//! category's other pages: the category of the page on screen, or, while the pointer rests on
//! another category's button (`timings.preview_rest_ms`, 200 ms), that category's, a PREVIEW in
//! the same row and at the same height, so nothing on the page moves. The pointer can travel down
//! into the row and click one; the preview stays while the pointer is on either row and goes
//! `timings.preview_leave_ms` (300 ms) after it leaves both, or at once on Escape ([`end_preview`],
//! from lib.rs). Theme > Menu and corners turns the preview off (`settings.nav_preview`).
//!
//! A row that does not fit across the window shows what fits in order and puts the rest under
//! MORE at its end (the "priority plus" pattern), never a third row.
//!
//! PLAY (2026-11-11, the operator: "Let's remove clicking play immediately starting the game"):
//! a press on Play, of any length, opens the Avatar page, the game's hub (pages/avatar.rs), and its row.
//! Nothing in the menu goes into the world by itself: the hub's Enter the world does, and the
//! Characters item opens the character picker. (Rung 2's press and hold, 800 ms straight into
//! the world, was taken out that day.)
//!
//! WHAT IS DATA: every button, its order, words, hint, icon, colour token and the page it opens
//! is data/gui/navigation.json (gui/navigation.rs reads it), the same file the website's menu is
//! drawn from. The sizes are theme tokens (`nav_primary_height` and its siblings, raised to a
//! finger's size on a phone: [`primary_height`] says how, 2026-11-28); the colours are
//! one token per category (`nav_cat_<id>`). A button is added, moved or renamed in the file, never
//! here. This file draws what the file says and does what a click asks.
//!
//! BACK AND FORWARD are drawn here, the app's history since rung 4 (gui/history.rs, the same
//! steps the mouse's side buttons and Alt+arrows walk), each dimmed with a hint saying why when it
//! has nowhere to go.
//!
//! COST (section 13's budget): two rows of at most nine buttons, laid out on frames the app draws
//! anyway; the menu is read once (no file read per frame); the hover state is a few numbers in
//! egui's memory. NOT a frame-cost stage: the menu is drawn only on frames a page covers, and the
//! frame costs throw those frames away (renderer/gpu_costs.rs `discard_frame`: no world was drawn),
//! so a `cpu.nav` stage would never be published (and a `cpu.span.*` cannot sit inside
//! `cpu.span.ui_run`). Its cost is measured headless instead: escape_menu_tests.rs
//! `the_two_rows_cost_a_small_part_of_a_frame` (printed with `--nocapture`).

use egui::{Color32, CornerRadius, FontId, Frame, Id, Rect, RichText, Sense, Stroke, StrokeKind, Vec2};
use humanity_core::i18n::{t, t_dyn};

use crate::gui::navigation::{self, Menu, NavButton, NavCategory};
use crate::gui::theme::Theme;
use crate::gui::widgets::hint::Hint;
use crate::gui::{GuiPage, GuiState, NavDisplayMode};

/// Where the hover state is kept in egui's memory.
const HOVER_ID: &str = "nav_rows_hover";
/// The category the second row last showed for a page of its own (a page the rows leave out, such
/// as Relay Control from the chat's sidebar, keeps the row it was opened under).
const DOCKED_ID: &str = "nav_rows_docked";
/// The secondary row's rect, last frame (the preview stays while the pointer is on either row).
const SECONDARY_RECT_ID: &str = "nav_rows_secondary_rect";
/// The two rows' More lists (egui popups).
const PRIMARY_MORE: &str = "nav_primary_more";
const SECONDARY_MORE: &str = "nav_secondary_more";
/// The space between two buttons of a row, and inside a button around its words.
const GAP: f32 = 5.0;
const PAD: f32 = 12.0;
const ICON_GAP: f32 = 7.0;

/// The pointer's rest and the preview, between frames.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Hover {
    /// The category the pointer rests on, and since when (egui's clock, seconds).
    resting: Option<(usize, f64)>,
    /// The category the second row previews.
    preview: Option<usize>,
    /// When the pointer left both rows while a preview showed.
    left_at: Option<f64>,
}

/// One frame's step of the preview (a pure function, so its timings are tested on their own):
/// `hovered` is the category button under the pointer, `in_rows` whether the pointer is on either
/// row, `docked` the category of the page on screen.
fn step(prev: Hover, now: f64, hovered: Option<usize>, in_rows: bool, docked: Option<usize>, on: bool, rest: f64, leave: f64) -> Hover {
    if !on {
        return Hover::default();
    }
    let mut h = prev;
    h.resting = match (hovered, prev.resting) {
        (Some(i), Some((j, since))) if i == j => Some((i, since)),
        (Some(i), _) => Some((i, now)),
        (None, _) => None,
    };
    if let Some((i, since)) = h.resting {
        if now - since >= rest {
            // Resting on the docked category's own button brings its row back.
            h.preview = if Some(i) == docked { None } else { Some(i) };
        }
    }
    if in_rows {
        h.left_at = None;
    } else if h.preview.is_some() {
        let left = *h.left_at.get_or_insert(now);
        if now - left >= leave {
            h.preview = None;
            h.left_at = None;
        }
    }
    h
}

/// Where this frame's choice of top bar is kept for [`rows_height`] (true: the one-row bar).
const ONE_ROW_ID: &str = "nav_one_row_bar";

/// Draw the top menu: the one-row bar (Back, Forward, Menu, the breadcrumb: pages/menu/bar.rs) or
/// the two rows, as [`menu_bar`] says, then the chat button (gui/chat_box.rs, where the notices bell
/// was until 2026-12-18) at the window's top-right corner. The Menu page covers the bar (it has its
/// own header with Back, docs/design/navigation-redesign.md section 4), so there only the button is
/// drawn, at the same corner of the Menu's header. With the four corners (pages/menu/corners.rs, 13.8
/// rung 1) the bar runs between the top two on every page, the Menu page included (the bar's Back is
/// the Menu's), the bottom bar holds the other two and the button stands on its band at the end of
/// Society's corner ([`chat_button_rect`], 13.12).
pub fn draw_nav_bar(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let one = menu_bar(state);
    ctx.data_mut(|d| d.insert_temp(Id::unique(ONE_ROW_ID), one));
    let corners = crate::gui::pages::menu::corners::on(state);
    // How the corners' buttons show, before anything measures them (13.23).
    use crate::gui::pages::menu::{prefs, realm_buttons};
    realm_buttons::set_display(ctx, prefs::corner_display(state.shell.nav.corner_display));
    if corners {
        // Life's corner first, so the keyboard reads the top bar from its left end (corners.rs).
        crate::gui::pages::menu::corners::draw_first(ctx, theme, state);
    }
    if state.shell.active_page != GuiPage::Menu || corners {
        if one {
            crate::gui::pages::menu::bar::draw(ctx, theme, state);
        } else {
            draw_rows(ctx, theme, state);
        }
    }
    if corners {
        crate::gui::pages::menu::corners::draw(ctx, theme, state);
    } else if crate::gui::pages::menu::corners::phone_realms(state) {
        // A phone showing the realms (13.21): its tint runs along the bar's foot, nothing to go round.
        crate::gui::pages::menu::corners::note_drawn(ctx, 0.0, 0.0);
    }
    // The chat button (where the notices bell was), at the corner beside help (or in its place
    // where there is no help button): every page with this header has it (gui/chat_box.rs).
    crate::gui::chat_box::button(ctx, theme, state);
}

/// Whether the top menu is the one-row bar (the Menu button and the breadcrumb) rather than the two
/// rows: the person's choice, else this device's own: a phone's is the bar, a computer's the rows
/// (question 2 of docs/design/navigation-redesign.md, decided 2026-11-30 by the orchestrator on the
/// operator's "get that menu fixed").
pub fn menu_bar(state: &GuiState) -> bool {
    crate::gui::pages::menu::prefs::menu_bar_on(state.shell.nav.top_bar, humanity_core::platform::device::phone())
}

/// Whether the help button (the "?", pages/keymap.rs) stands at the corner: on a computer's two
/// rows only. A phone has no F1 and nothing for its keys list to say (2026-11-23), and with the
/// one-row bar help is a chapter of the Menu page (section 2, item 5).
pub fn help_button_shown(state: &GuiState) -> bool {
    !humanity_core::platform::device::phone() && !menu_bar(state)
}

/// Escape, first: end the second row's preview, or close a More list, when one is showing (section
/// 10.4, rule 1: Escape closes the nearest thing open). True when it did, so the key does nothing
/// else (lib.rs).
pub fn end_preview(ctx: &egui::Context) -> bool {
    let id = Id::unique(HOVER_ID);
    let h: Hover = ctx.data(|d| d.get_temp(id)).unwrap_or_default();
    let more_open = egui::Popup::is_id_open(ctx, Id::unique(PRIMARY_MORE)) || egui::Popup::is_id_open(ctx, Id::unique(SECONDARY_MORE));
    if h.preview.is_none() && !more_open {
        return false;
    }
    ctx.data_mut(|d| d.insert_temp(id, Hover::default()));
    if more_open {
        egui::Popup::close_all(ctx);
    }
    true
}

/// The y offset that centres a square of `size` in the primary row, for the buttons anchored at
/// the window's top-right corner (the chat button, help).
pub fn corner_y(ctx: &egui::Context, theme: &Theme, size: f32) -> f32 {
    // A phone's row is exactly a finger tall, and so are its corner buttons ([`finger`]).
    let edge = if finger(ctx).is_some() { 0.0 } else { 2.0 };
    ((primary_height(ctx, theme) - size) * 0.5).max(edge)
}

/// How far the two rows (and the line under them) reach down the window, in points: where the
/// pinned help panel hangs from, and the line every hint of the rows' buttons opens under
/// (`Hint::hint_below`), so no hint covers the secondary row (the operator, 2026-11-04: "The
/// tooltip popup blocks the secondary top menu buttons.").
pub fn rows_height(ctx: &egui::Context, theme: &Theme) -> f32 {
    // The one-row bar has no second row (pages/menu/bar.rs): the choice as last drawn, else a
    // phone's own (the bar) before the first frame.
    let one = ctx.data(|d| d.get_temp::<bool>(Id::unique(ONE_ROW_ID))).unwrap_or_else(humanity_core::platform::device::phone);
    if one {
        return primary_height(ctx, theme) + theme.nav_separator_height;
    }
    primary_height(ctx, theme) + secondary_height(ctx, theme) + theme.nav_separator_height
}

/// THE ROWS ON A PHONE (2026-11-28, BUG-417). A finger needs the theme's touch target (44 points
/// by default) either way, and the theme's row sizes are a desktop's (buttons 36 and 30 points
/// tall). While the touch sizes are on (widgets/touch.rs; the theme turns them on exactly on a
/// phone) each row is exactly the touch target tall and its buttons fill it, every one at least the
/// touch target wide too. With the default theme the two rows then take what the desktop's take (44
/// and 44 against 48 and 40), so nothing under them on a phone loses room: a first try at 48 and 48
/// cost the chat's turned phone a part of its fourth line of messages (chat/phone_layout_tests.rs)
/// and the Files page its fit. A desktop draws the theme's sizes as before. Read from the context
/// rather than the phone switch, so a test lays the phone's rows out with the phone's style
/// (gui/phone_path_tests.rs measures them).
fn finger(ctx: &egui::Context) -> Option<f32> {
    crate::gui::widgets::touch::target(ctx)
}

/// The primary row's height ([`finger`]).
pub fn primary_height(ctx: &egui::Context, theme: &Theme) -> f32 {
    finger(ctx).unwrap_or(theme.nav_primary_height)
}

/// The secondary row's height ([`finger`]).
pub fn secondary_height(ctx: &egui::Context, theme: &Theme) -> f32 {
    finger(ctx).unwrap_or(theme.nav_secondary_height)
}

/// The primary row's buttons' height ([`finger`]).
pub(crate) fn primary_button_height(ctx: &egui::Context, theme: &Theme) -> f32 {
    finger(ctx).unwrap_or(theme.nav_primary_button_height.min(theme.nav_primary_height))
}

/// The secondary row's tabs' height ([`finger`]).
fn secondary_button_height(ctx: &egui::Context, theme: &Theme) -> f32 {
    finger(ctx).unwrap_or(theme.nav_secondary_button_height.min(theme.nav_secondary_height))
}

/// The least width of a button in either row: a finger's on a phone ([`finger`]), none on a desktop.
pub(crate) fn least_width(ctx: &egui::Context) -> f32 {
    finger(ctx).unwrap_or(0.0)
}

/// The side of the two square buttons in the window's top-right corner (help, and the chat button
/// beside it): `keymap::HELP_TOGGLE_SIZE` on a desktop; on a phone a finger's height (the theme's
/// `touch_target`, which the theme makes every control's least height there), held inside the
/// primary row. Read from the style's control height rather than the phone switch, so a test lays
/// out the phone's corner with the phone's style.
pub fn corner_size(ctx: &egui::Context, theme: &Theme) -> f32 {
    let control = ctx.global_style().spacing.interact_size.y;
    // A phone's row is exactly a finger tall ([`finger`]), so its corner buttons fill it.
    let room = if finger(ctx).is_some() { 0.0 } else { 4.0 };
    control.max(crate::gui::pages::keymap::HELP_TOGGLE_SIZE).min((primary_height(ctx, theme) - room).max(crate::gui::pages::keymap::HELP_TOGGLE_SIZE))
}

/// Where the corner button `slot` stands (0: help, at the right edge; 1: the chat button, left of
/// it), in the window's points: worked out from the screen and the size alone, centred in the
/// primary row. (2026-11-23: anchored by the size they had last frame, the two stood off the
/// right edge on a phone's first frame, which a phone drawing only on change could keep, and help,
/// a finger tall, hung below its row.)
pub fn corner_rect(ctx: &egui::Context, theme: &Theme, slot: usize) -> Rect {
    let size = corner_size(ctx, theme);
    let screen = ctx.content_rect();
    let right = screen.right() - 8.0 - slot as f32 * (size + CORNER_GAP);
    Rect::from_min_size(egui::pos2(right - size, screen.top() + corner_y(ctx, theme, size)), Vec2::splat(size))
}

/// The gap between the two corner buttons (help, and the chat button left of it).
pub const CORNER_GAP: f32 = 6.0;

/// Where the chat button stands: on its band at the end of Society's corner in the bottom bar while
/// the four corners show (pages/menu/corners.rs), else its slot at the window's top-right corner.
pub fn chat_button_rect(ctx: &egui::Context, theme: &Theme, state: &GuiState) -> Rect {
    if crate::gui::pages::menu::corners::on(state) {
        return crate::gui::pages::menu::corners::chat_rect(ctx, theme);
    }
    corner_rect(ctx, theme, chat_slot(!help_button_shown(state)))
}

/// Which corner slot the chat button stands in: beside help (slot 1) where the help button stands,
/// in help's own place (slot 0, the right edge) where it does not (a phone, the one-row bar:
/// [`help_button_shown`]).
pub fn chat_slot(no_help: bool) -> usize {
    if no_help {
        0
    } else {
        1
    }
}

/// The room the window's top-right corner keeps for the help button and the chat button, which
/// stand there and are not laid out in the row.
pub(crate) fn corner_reserve(ctx: &egui::Context, theme: &Theme, help: bool) -> f32 {
    if !help {
        return corner_size(ctx, theme) + 18.0; // the chat button alone: no help button (a phone, the one-row bar)
    }
    2.0 * corner_size(ctx, theme) + CORNER_GAP + 18.0
}

/// A response named for assistive technology (its words, and whether it is the current one), so
/// a Tab stop says what it is (WCAG 4.1.2; the a11y Tab walk holds every stop to it).
pub(crate) fn named(resp: egui::Response, enabled: bool, selected: Option<bool>, words: &str) -> egui::Response {
    resp.widget_info(|| match selected {
        Some(s) => egui::WidgetInfo::selected(egui::Role::Button, enabled, s, words),
        None => egui::WidgetInfo::labeled(egui::Role::Button, enabled, words),
    });
    resp
}

pub(crate) fn tint(c: Color32, a: u8) -> Color32 {
    crate::gui::theme::translucent(c, a)
}

pub(crate) fn colour(theme: &Theme, cat: &NavCategory) -> Color32 {
    navigation::colour_of(&cat.colour).map_or(theme.text_muted(), |c| c(theme))
}

/// Open an entry's page: a menu click is a step BESIDE the page you were on (gui/history.rs), so
/// Back returns to that page while Escape on the new one goes into the world, never through the
/// pages before it (v0.195). The world's entries go in through Play's one way in (pages/avatar.rs);
/// a Dev row item opens its part of the Dev page, and the Dev button the developer's tools.
pub(crate) fn open(state: &mut GuiState, b: &NavButton) {
    if b.page == GuiPage::None {
        crate::gui::pages::avatar::enter_world(state, b.picker());
        return;
    }
    if b.page == GuiPage::Dev {
        state.shell.active_dev_section = b.section.clone().unwrap_or_else(|| crate::gui::pages::dev_tab::FIRST_SECTION.to_string());
    }
    state.go(b.page, crate::gui::How::Beside);
}

/// The category whose row docks under the primary row: the page on screen's, else the last one
/// that had one.
fn docked(ctx: &egui::Context, menu: &Menu, state: &GuiState) -> (Option<usize>, Option<usize>) {
    let id = Id::unique(DOCKED_ID);
    match menu.place_of(state.shell.active_page, &state.shell.active_dev_section) {
        Some((ci, item)) => {
            ctx.data_mut(|d| d.insert_temp(id, ci));
            (Some(ci), item)
        }
        None => (ctx.data(|d| d.get_temp::<usize>(id)).filter(|ci| *ci < menu.desktop.len()), None),
    }
}

/// A button's width in a row, from its words and whether its icon shows.
fn button_width(ui: &egui::Ui, words: &str, size: f32, icon: Option<f32>, show_words: bool) -> f32 {
    let w = if show_words { ui.painter().layout_no_wrap(words.to_string(), FontId::proportional(size), Color32::PLACEHOLDER).size().x } else { 0.0 };
    let i = icon.unwrap_or(0.0);
    let g = if icon.is_some() && show_words { ICON_GAP } else { 0.0 };
    PAD + i + g + w + PAD
}

/// How many of `widths` fit in `room` in order, with a More of `more_w` after them when not all do.
fn fitting(widths: &[f32], room: f32, more_w: f32) -> usize {
    let total: f32 = widths.iter().sum::<f32>() + GAP * widths.len().saturating_sub(1) as f32;
    if total <= room {
        return widths.len();
    }
    let mut used = more_w;
    let mut n = 0;
    for w in widths {
        if used + w + GAP > room {
            break;
        }
        used += w + GAP;
        n += 1;
    }
    n
}

#[derive(Clone, Copy, PartialEq)]
enum Look {
    Idle,
    Hovered,
    Previewed,
    Active,
}

fn draw_rows(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    // The active button's channeling colour animates (the RGB language of the menu, v0.177): it
    // asks for every frame, but only while something in it moves (`menu_moves`).
    if menu_moves(theme, state.acting.attack_pulse_active, humanity_core::platform::device::phone()) {
        ctx.request_repaint();
    }
    let menu = crate::gui::navigation::menu();
    let timings = menu.file.timings;
    let now = ctx.input(|i| i.time);
    let (docked_cat, docked_item) = docked(ctx, &menu, state);
    let hover_id = Id::unique(HOVER_ID);
    let prev: Hover = ctx.data(|d| d.get_temp(hover_id)).unwrap_or_default();
    let shown_before = prev.preview.or(docked_cat);

    let primary = primary_row(ctx, theme, state, &menu, docked_cat, prev.preview);
    if primary.clicked {
        // A click goes somewhere: the row is the new page's, and any preview ends.
        ctx.data_mut(|d| d.insert_temp(hover_id, Hover::default()));
    } else {
        let pointer = ctx.input(|i| i.pointer.hover_pos());
        let secondary_last: Rect = ctx.data(|d| d.get_temp(Id::unique(SECONDARY_RECT_ID))).unwrap_or(Rect::NOTHING);
        let in_more = egui::Popup::is_id_open(ctx, Id::unique(SECONDARY_MORE));
        let in_rows = in_more || pointer.is_some_and(|p| primary.rect.contains(p) || secondary_last.contains(p));
        let h = step(prev, now, primary.hovered, in_rows, docked_cat, state.prefs.settings.nav_preview, timings.preview_rest_ms as f64 / 1000.0, timings.preview_leave_ms as f64 / 1000.0);
        // The timers ask for a repaint when they end (the row would otherwise wait for input).
        if let Some((_, since)) = h.resting.filter(|_| h.preview.is_none()) {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64((since + timings.preview_rest_ms as f64 / 1000.0 - now).max(0.0)));
        }
        ctx.data_mut(|d| d.insert_temp(hover_id, h));
    }
    let h: Hover = ctx.data(|d| d.get_temp(hover_id)).unwrap_or_default();
    // What the second row shows: the preview, or the page on screen's own row. (A click this frame
    // already moved the page; its row comes next frame, the frame after the click.)
    let shown = if primary.clicked { shown_before } else { h.preview.or(docked_cat) };
    let previewing = h.preview.is_some() && !primary.clicked;
    if !menu.desktop.is_empty() {
        let rect = secondary_row(ctx, theme, state, &menu, shown, if previewing { None } else { docked_item }, previewing, primary.first_x);
        ctx.data_mut(|d| d.insert_temp(Id::unique(SECONDARY_RECT_ID), rect));
    }
    // The RGB line under the two rows (v0.177's design language).
    let attack_pulse = state.acting.attack_pulse_active;
    rgb_separator(ctx, theme, "nav_one_tier_sep", attack_pulse);
}

/// What the primary row reports to the frame: the category under the pointer, the row's rect,
/// where its first category starts (the second row lines up under it), and whether a click on it
/// went somewhere.
struct PrimaryOut {
    hovered: Option<usize>,
    rect: Rect,
    first_x: f32,
    clicked: bool,
}

fn primary_row(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, menu: &Menu, docked: Option<usize>, preview: Option<usize>) -> PrimaryOut {
    let mut out = PrimaryOut { hovered: None, rect: Rect::NOTHING, first_x: 0.0, clicked: false };
    ctx.root_ui(|root| egui::Panel::top("nav_primary")
        .exact_size(primary_height(ctx, theme))
        .frame(Frame::NONE.fill(theme.bg_card()).inner_margin(egui::Margin::symmetric(8, 0)))
        // The RGB line under both rows is the divider; the panel's own grey line would double it.
        .show_separator_line(false)
        .show(root, |ui| {
            let full = ui.max_rect();
            out.rect = ui.min_rect().union(full).expand2(egui::vec2(8.0, 0.0));
            let cy = full.center().y;
            // A finger's size on a phone (`finger`): the arrows and Aa are squares of it.
            let bh = primary_button_height(ctx, theme);
            let least = least_width(ctx);
            let mode = state.shell.nav.display;
            let mut x = full.left();

            // Back and Forward (rung 2 draws them; rung 4 is the history they walk).
            for back in [true, false] {
                let r = Rect::from_min_size(egui::pos2(x, cy - bh / 2.0), Vec2::splat(bh));
                arrow_button(ui, theme, state, r, back);
                x = r.right() + 3.0;
            }
            x += 10.0;
            out.first_x = x;

            // The Aa switch, at the right end before the corner the chat button and help keep.
            let aa_w = bh;
            let aa = Rect::from_min_size(egui::pos2(full.right() - corner_reserve(ctx, theme, help_button_shown(state)) - aa_w, cy - bh / 2.0), Vec2::new(aa_w, bh));

            // The categories that fit, in order; the rest under More.
            let size = theme.font_size_body;
            let icon = mode.show_icon().then_some(theme.nav_icon_size);
            let widths: Vec<f32> = menu.desktop.iter().map(|c| button_width(ui, t_dyn(&c.button.label), size, icon, mode.show_label()).max(least)).collect();
            let more_w = button_width(ui, t("nav.more"), size, None, true).max(least) + GAP;
            // The language button before it (menu/language_button.rs).
            let lang_w = super::menu::language_button::width(theme).max(least);
            let lang = Rect::from_min_size(egui::pos2(aa.left() - 3.0 - lang_w, aa.top()), Vec2::new(lang_w, bh));
            // The Guide button before that (menu/guide_button.rs).
            let guide = lang.translate(Vec2::new(-lang_w - 3.0, 0.0));
            let fit = fitting(&widths, (guide.left() - 10.0 - x).max(0.0), more_w);
            for (ci, cat) in menu.desktop.iter().enumerate().take(fit) {
                let r = Rect::from_min_size(egui::pos2(x, cy - bh / 2.0), Vec2::new(widths[ci], bh));
                let look = if Some(ci) == docked {
                    Look::Active
                } else if Some(ci) == preview {
                    Look::Previewed
                } else {
                    Look::Idle
                };
                let (hovered, clicked) = category_button(ui, theme, state, r, cat, look, mode, full.bottom());
                if hovered {
                    out.hovered = Some(ci);
                }
                out.clicked |= clicked;
                x = r.right() + GAP;
            }
            if fit < menu.desktop.len() {
                let r = Rect::from_min_size(egui::pos2(x, cy - bh / 2.0), Vec2::new(more_w - GAP, bh));
                let active = docked.is_some_and(|d| d >= fit);
                let rest: Vec<(bool, &NavButton)> = menu.desktop.iter().enumerate().skip(fit).map(|(ci, c)| (Some(ci) == docked, &c.button)).collect();
                // Marked in the page's category's colour when that category is in its list.
                let col = docked.and_then(|d| menu.desktop.get(d)).map_or(theme.accent(), |c| colour(theme, c));
                out.clicked |= more_button(ui, theme, state, r, Id::unique(PRIMARY_MORE), active.then_some(col), &rest, size);
            }

            super::menu::guide_button::draw(ui, theme, state, guide, super::menu::language_button::At::Bar(rows_height(ctx, theme)));
            super::menu::language_button::draw(ui, theme, state, lang, super::menu::language_button::At::Bar(rows_height(ctx, theme)));

            let aa_resp = named(ui.interact(aa, Id::unique("nav_display_mode"), Sense::click()), true, None, t("nav.display_mode"));
            let fill = if aa_resp.hovered() { theme.hover_over(theme.bg_secondary()) } else { theme.bg_secondary() };
            ui.painter().rect_filled(aa, CornerRadius::same(6), fill);
            if aa_resp.hovered() {
                ui.painter().rect_stroke(aa, CornerRadius::same(6), theme.hover_stroke(), egui::StrokeKind::Inside);
            }
            ui.painter().text(aa.center(), egui::Align2::CENTER_CENTER, mode.glyph(), FontId::proportional(theme.font_size_small), theme.text_muted());
            if aa_resp.called(t("nav.display_mode")).hint_below(rows_height(ctx, theme), "nav.display_mode_hint").clicked() {
                state.shell.nav.display = state.shell.nav.display.next();
                // Saved at once (v0.1066): the choice used to be lost on every restart.
                state.save_settings();
            }
        }));
    out
}

/// Back's or Forward's click area at `r`, named: whether it has somewhere to go, its response and its
/// hint's key (the one saying why when it has not).
pub(crate) fn arrow_area(ui: &mut egui::Ui, state: &GuiState, r: Rect, back: bool) -> (bool, egui::Response, &'static str) {
    let can = if back { state.shell.history.can_back() } else { state.shell.history.can_forward() };
    let (name, hint) = match (back, can) {
        (true, true) => ("nav.back", "nav.back_hint"),
        (true, false) => ("nav.back", "nav.back_none_hint"),
        (false, true) => ("nav.forward", "nav.forward_hint"),
        (false, false) => ("nav.forward", "nav.forward_none_hint"),
    };
    let id = Id::unique(if back { "nav_back" } else { "nav_forward" });
    // Disabled when there is nowhere to go: not a Tab stop and not clickable, its hint still under
    // the pointer (the hint system's disabled hover).
    let resp = ui.add_enabled_ui(can, |ui| named(ui.interact(r, id, Sense::click()), can, None, t(name))).inner;
    (can, resp.called(t(name)), hint)
}

/// The arrow itself, a square of `size` round `at`.
pub(crate) fn paint_arrow(p: &egui::Painter, at: egui::Pos2, size: f32, ink: Color32, back: bool) {
    let r = Rect::from_center_size(at, egui::Vec2::splat(size));
    if back {
        crate::gui::widgets::icons::paint_arrow_left(p, r, ink);
    } else {
        crate::gui::widgets::icons::paint_arrow_right(p, r, ink);
    }
}

/// Go where Back or Forward goes: the app's history (gui/history.rs), as the mouse's side buttons and
/// Alt+arrows.
pub(crate) fn arrow_go(ctx: &egui::Context, state: &mut GuiState, back: bool) {
    if back {
        crate::gui::history::ask_back(ctx, state);
    } else {
        state.forward();
    }
}

/// Back or Forward, an arrow in a square (dimmed, with a hint saying why, when it has nowhere to
/// go). With the four corners they are bands of the bar (menu/bar.rs `arrow_band`).
pub(crate) fn arrow_button(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, r: Rect, back: bool) {
    let (can, resp, hint) = arrow_area(ui, state, r, back);
    let hovered = can && resp.hovered();
    let fill = if hovered { theme.hover_over(theme.bg_secondary()) } else { theme.bg_secondary() };
    let ink = if can { theme.text_primary() } else { tint(theme.text_muted(), 110) };
    ui.painter().rect_filled(r, CornerRadius::same(6), fill);
    if hovered {
        ui.painter().rect_stroke(r, CornerRadius::same(6), theme.hover_stroke(), egui::StrokeKind::Inside);
    }
    paint_arrow(ui.painter(), r.center(), r.height() * ARROW, ink, back);
    if resp.hint_below(rows_height(ui.ctx(), theme), hint).clicked() && can {
        arrow_go(ui.ctx(), state, back);
    }
}

/// How large Back's and Forward's arrow is, of its button's height.
pub(crate) const ARROW: f32 = 0.44;

/// One category's button in the primary row. Returns (the pointer is on it, a click went
/// somewhere). Every one, Play's included, opens its page and nothing more (2026-11-11).
#[allow(clippy::too_many_arguments)]
fn category_button(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, rect: Rect, cat: &NavCategory, look: Look, mode: NavDisplayMode, row_bottom: f32) -> (bool, bool) {
    let b = &cat.button;
    let id = Id::unique(("nav_primary", cat.id.as_str()));
    let words = t_dyn(&b.label);
    // Play's senses a drag too, so a press held past a click's length still reads as a press on
    // it when let go (`drag_stopped` below): hands used to rung 2's hold land on the hub.
    let drag = if b.page == GuiPage::Avatar { Sense::DRAG } else { Sense::empty() };
    let resp = named(ui.interact(rect, id, Sense::click() | drag), true, Some(look == Look::Active), words);
    let col = colour(theme, cat);
    let look = if look == Look::Idle && resp.hovered() { Look::Hovered } else { look };
    let time = menu_time(ui.ctx(), state.acting.attack_pulse_active);
    let (fill, stroke) = match look {
        Look::Active => (tint(col, 46), Stroke::new(theme.nav_active_border_width, channeling_color(theme, time, state.acting.attack_pulse_active, col))),
        Look::Previewed => (tint(col, 30), Stroke::new(theme.nav_hover_border_width, col)),
        Look::Hovered => (tint(col, 22), Stroke::new(theme.nav_hover_border_width, theme.nav_legacy_blue())),
        Look::Idle => (tint(col, 12), Stroke::new(1.0_f32, tint(col, 90))),
    };
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(6), fill);
    painter.rect_stroke(rect, CornerRadius::same(6), stroke, StrokeKind::Inside);
    if look == Look::Active {
        // The category's colour runs down into its row.
        let bar = Rect::from_min_size(egui::pos2(rect.left() + 8.0, row_bottom - 3.0), Vec2::new((rect.width() - 16.0).max(0.0), 3.0));
        painter.rect_filled(bar, CornerRadius::ZERO, col);
    }
    let ink = if look == Look::Idle { theme.text_secondary() } else { theme.text_strong() };
    let mut x = rect.left() + PAD;
    if mode.show_icon() {
        let s = theme.nav_icon_size;
        let ir = Rect::from_min_size(egui::pos2(x, rect.center().y - s / 2.0), Vec2::splat(s));
        if let Some(icon) = crate::gui::widgets::icons::named(&b.icon) {
            icon.paint(painter, ir, ink);
        }
        x += s + ICON_GAP;
    }
    if mode.show_label() {
        let g = painter.layout_no_wrap(words.to_string(), FontId::proportional(theme.font_size_body), ink);
        painter.galley(egui::pos2(x, rect.center().y - g.size().y / 2.0), g, ink);
    }
    // Unread messages anywhere: a dot on the Chat button, so chat activity shows from every page
    // (v0.719).
    if b.page == GuiPage::Chat && (state.chat.chat_dms.iter().any(|d| d.unread) || state.chat.chat_channels.iter().any(|c| c.unread)) {
        painter.circle_filled(egui::pos2(rect.right() - 5.0, rect.top() + 5.0), 3.0, theme.danger());
    }
    let hovered = resp.hovered();
    let mut clicked = false;
    // Its hint under both rows, never over the secondary row the pointer goes to next.
    let resp = if mode.show_label() { resp } else { resp.called(words) };
    let resp = resp.hint_dyn_below(rows_height(ui.ctx(), theme), &b.hint);
    // egui counts a press up to `max_click_duration` (0.8 s) as a click; a longer press on Play is
    // still a press on Play, so it opens the hub too rather than doing nothing.
    let long_press = b.page == GuiPage::Avatar && resp.drag_stopped();
    if resp.clicked() || long_press {
        open(state, b);
        clicked = true;
    }
    (hovered, clicked)
}

/// A row's More: its button, and while open the list of the entries that did not fit. True when
/// an entry was chosen.
#[allow(clippy::too_many_arguments)]
/// `active` is the colour it is marked in when the page on screen is in its list.
fn more_button(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, r: Rect, popup: Id, active: Option<Color32>, rest: &[(bool, &NavButton)], size: f32) -> bool {
    let resp = named(ui.interact(r, popup.with("button"), Sense::click()), true, Some(active.is_some()), t("nav.more"));
    let fill = if let Some(col) = active { tint(col, 46) } else { theme.bg_secondary() };
    let fill = if resp.hovered() { theme.hover_over(fill) } else { fill };
    let painter = ui.painter();
    painter.rect_filled(r, CornerRadius::same(6), fill);
    if resp.hovered() {
        painter.rect_stroke(r, CornerRadius::same(6), theme.hover_stroke(), egui::StrokeKind::Inside);
    }
    let ink = if active.is_some() || resp.hovered() { theme.text_strong() } else { theme.text_secondary() };
    let g = painter.layout_no_wrap(t("nav.more").to_string(), FontId::proportional(size), ink);
    painter.galley(egui::pos2(r.left() + PAD, r.center().y - g.size().y / 2.0), g, ink);
    // Its hint under both rows; the list opens under the button itself.
    let resp = resp.hint_below(rows_height(ui.ctx(), theme), "nav.more_hint");
    let mut chosen: Option<NavButton> = None;
    crate::gui::widgets::drop_down::drop_down(&resp, popup, false, egui::PopupCloseBehavior::CloseOnClick, |ui| {
        ui.set_min_width(180.0);
        for (is_here, b) in rest {
            let words = RichText::new(t_dyn(&b.label)).size(size);
            if ui.selectable_label(*is_here, words).hint_dyn(&b.hint).clicked() {
                chosen = Some((*b).clone());
            }
        }
    });
    if let Some(b) = chosen {
        egui::Popup::close_id(ui.ctx(), popup);
        open(state, &b);
        return true;
    }
    false
}

/// The secondary row: `shown`'s pages (the docked category's, or a previewed one, tinted in its
/// colour), the page on screen marked, More for what does not fit. Returns the row's rect.
#[allow(clippy::too_many_arguments)]
fn secondary_row(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, menu: &Menu, shown: Option<usize>, here: Option<usize>, previewing: bool, first_x: f32) -> Rect {
    let mut rect = Rect::NOTHING;
    let cat = shown.and_then(|ci| menu.desktop.get(ci));
    let col = cat.map_or(theme.text_muted(), |c| colour(theme, c));
    ctx.root_ui(|root| egui::Panel::top("nav_secondary")
        .exact_size(secondary_height(ctx, theme))
        .frame(Frame::NONE.fill(theme.bg_secondary()).inner_margin(egui::Margin::symmetric(8, 0)))
        .show_separator_line(false)
        .show(root, |ui| {
            let full = ui.max_rect();
            rect = full.expand2(egui::vec2(8.0, 0.0));
            ui.painter().rect_filled(rect, CornerRadius::ZERO, tint(col, if previewing { 26 } else { 12 }));
            let Some(cat) = cat else { return };
            let cy = full.center().y;
            // A finger's size on a phone (`finger`), the tabs in the sideways row included: sliding
            // the row does not make a tab any bigger.
            let bh = secondary_button_height(ctx, theme);
            let least = least_width(ctx);
            let size = theme.nav_secondary_font_size;
            let widths: Vec<f32> = cat.items.iter().map(|b| button_width(ui, t_dyn(&b.label), size, None, true).max(least)).collect();
            // ON A PHONE the row keeps no More of its own (2026-11-27, docs/design/chat-layout.md,
            // "The phone layout", target 2: the operator's phone showed a More in each row): the
            // primary row's More is the one More, and this row shows its tabs from its left edge,
            // sliding sideways under the finger for any that do not fit.
            if humanity_core::platform::device::phone() {
                let total = widths.iter().sum::<f32>() + GAP * widths.len().saturating_sub(1) as f32;
                egui::ScrollArea::horizontal()
                    .id_salt("nav_secondary_scroll")
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                    .show(ui, |ui| {
                        let (strip, _) = ui.allocate_exact_size(Vec2::new(total, full.height()), Sense::hover());
                        let mut x = strip.left();
                        for (ii, b) in cat.items.iter().enumerate() {
                            let r = Rect::from_min_size(egui::pos2(x, strip.center().y - bh / 2.0), Vec2::new(widths[ii], bh));
                            secondary_tab(ui, theme, state, r, b, here == Some(ii), col, size);
                            x = r.right() + GAP;
                        }
                    });
                return;
            }
            let more_w = button_width(ui, t("nav.more"), size, None, true).max(least) + GAP;
            let x0 = first_x.max(full.left());
            let fit = fitting(&widths, (full.right() - x0).max(0.0), more_w);
            let mut x = x0;
            for (ii, b) in cat.items.iter().enumerate().take(fit) {
                let r = Rect::from_min_size(egui::pos2(x, cy - bh / 2.0), Vec2::new(widths[ii], bh));
                secondary_tab(ui, theme, state, r, b, here == Some(ii), col, size);
                x = r.right() + GAP;
            }
            if fit < cat.items.len() {
                let r = Rect::from_min_size(egui::pos2(x, cy - bh / 2.0), Vec2::new(more_w - GAP, bh));
                let active = here.is_some_and(|i| i >= fit);
                let rest: Vec<(bool, &NavButton)> = cat.items.iter().enumerate().skip(fit).map(|(ii, b)| (here == Some(ii), b)).collect();
                more_button(ui, theme, state, r, Id::unique(SECONDARY_MORE), active.then_some(col), &rest, size);
            }
        }));
    rect
}

/// One page's tab in the secondary row at `r`: marked when it is the page on screen, its hint under
/// both rows, so it never covers the buttons beside it.
#[allow(clippy::too_many_arguments)]
fn secondary_tab(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, r: Rect, b: &NavButton, is_here: bool, col: Color32, size: f32) {
    let id = Id::unique(("nav_secondary", b.id.as_str()));
    let words = t_dyn(&b.label);
    let resp = named(ui.interact(r, id, Sense::click()), true, Some(is_here), words);
    let painter = ui.painter();
    if is_here {
        painter.rect_filled(r, CornerRadius::same(5), tint(col, 40));
        painter.rect_filled(Rect::from_min_size(egui::pos2(r.left() + 6.0, r.bottom() - 3.0), Vec2::new(r.width() - 12.0, 3.0)), CornerRadius::same(1), col);
    } else if resp.hovered() {
        painter.rect_filled(r, CornerRadius::same(5), tint(col, 24));
    }
    let ink = if is_here || resp.hovered() { theme.text_strong() } else { theme.text_secondary() };
    let g = painter.layout_no_wrap(words.to_string(), FontId::proportional(size), ink);
    painter.galley(egui::pos2(r.left() + PAD, r.center().y - g.size().y / 2.0), g, ink);
    if resp.hint_dyn_below(rows_height(ui.ctx(), theme), &b.hint).clicked() {
        open(state, b);
    }
}

/// Pin the second row's preview on a category (the snapshots: a picture has no pointer to rest).
#[cfg(test)]
pub(crate) fn preview_for_snapshot(ctx: &egui::Context, category: &str) {
    let ci = crate::gui::navigation::menu().desktop.iter().position(|c| c.id == category);
    ctx.data_mut(|d| d.insert_temp(Id::unique(HOVER_ID), Hover { resting: None, preview: ci, left_at: None }));
}

/// Convert HSV to RGB Color32. theme-exempt: pure math helper.
pub(crate) fn hsv_to_rgb(h: f32, s: f32, v: f32) -> Color32 {
    let i = (h * 6.0).floor() as i32;
    let f = h * 6.0 - i as f32;
    let p = v * (1.0 - s);
    let q = v * (1.0 - f * s);
    let t = v * (1.0 - (1.0 - f) * s);
    let (r, g, b) = match i % 6 {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    Color32::from_rgb((r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8)
}

/// Whether the menu moves by itself and so asks for every frame: the theme's animations on with a
/// moving style on the active button or the separator line, or an attack pulse (a signal, which
/// moves whatever the style). ON A PHONE the ambient colour cycle holds still (2026-11-20): a phone
/// draws only when something changes (engine/redraw.rs), and a colour cycling forever on the menu,
/// which is on every page, would be a frame every frame on every page, the battery drain the reactive
/// redraw exists to stop. An attack pulse still moves there.
fn menu_moves(theme: &Theme, attack_pulse: bool, phone: bool) -> bool {
    use crate::gui::theme::anim;
    if !theme.animations_enabled {
        return false;
    }
    if attack_pulse {
        return true;
    }
    let moving = |m: u8| m == anim::RGB_CYCLE || m == anim::PULSE;
    !phone && (moving(theme.nav_active_border_animation) || moving(theme.nav_separator_animation))
}

/// The time the menu's colours are drawn at: the clock, or on a phone with no attack pulse a fixed
/// moment, so the colour holds still between the frames a phone draws (`menu_moves`).
pub(crate) fn menu_time(ctx: &egui::Context, attack_pulse: bool) -> f32 {
    if humanity_core::platform::device::phone() && !attack_pulse {
        0.0
    } else {
        ctx.input(|i| i.time) as f32
    }
}

/// Active-element "channeling" color, theme-aware (v0.177.0).
///
/// Reads `theme.nav_active_border_animation` (RGB_CYCLE / SOLID / PULSE / OFF)
/// and `theme.attack_indicator_style` (PULSE_RED / PULSE_YELLOW / FLASH_WHITE
/// / BORDER_ONLY / NONE) plus `animations_enabled` master switch + the speed
/// multipliers. `fallback` is the contextual color used in SOLID mode (e.g.
/// the active category's tinted color) and as the BORDER_ONLY attack color.
///
/// Shared by active nav buttons + the RGB separator so all attention-grabbing
/// elements animate in lockstep. Under an attack pulse it is the attack alert's line colour
/// (gui/attack_alert.rs `look`, since BUG-569 the theme's danger and warning tokens rather than
/// pure reds and yellows), the same colour the alert gives every line and border on the page; with
/// "None (sound only)" the pulse changes nothing here.
pub fn channeling_color(
    theme: &Theme,
    time: f32,
    attack_pulse: bool,
    fallback: Color32,
) -> Color32 {
    use crate::gui::theme::anim;

    if attack_pulse {
        if let Some(look) = crate::gui::attack_alert::look(theme, time) {
            return look.line();
        }
    }

    if !theme.animations_enabled {
        // Hold a static color when animations are disabled.
        return fallback;
    }

    // Non-attack path: separator/active-border animation style.
    let speed = theme.nav_separator_animation_speed.max(0.0);
    match theme.nav_active_border_animation {
        anim::OFF => fallback,
        anim::SOLID => fallback,
        anim::RGB_CYCLE => {
            let hue = (time * 0.3 * speed) % 1.0;
            hsv_to_rgb(hue.rem_euclid(1.0), 0.9, 1.0)
        }
        anim::PULSE => {
            let t = (time * 2.0 * speed).sin() * 0.5 + 0.5;
            let v = 0.4 + 0.6 * t;
            // theme-exempt: brightness modulation of fallback color.
            Color32::from_rgb(
                (fallback.r() as f32 * v) as u8,
                (fallback.g() as f32 * v) as u8,
                (fallback.b() as f32 * v) as u8,
            )
        }
        _ => fallback,
    }
}

/// Thin horizontal separator panel under the two rows. Honors
/// `theme.nav_separator_animation` (OFF / SOLID / RGB_CYCLE / PULSE)
/// and `animations_enabled` master switch. Returns early without
/// allocating panel space when style == OFF.
pub(crate) fn rgb_separator(ctx: &egui::Context, theme: &Theme, panel_id: &'static str, attack_pulse: bool) {
    separator(ctx, theme, panel_id, attack_pulse, None);
}

/// [`rgb_separator`], or solid in `realm`'s colour when given: a phone showing the realms draws the
/// line in the colour of the realm lit (pages/menu/corners.rs `line`, 13.21). The attack pulse
/// still takes it over, for safety, as it takes over a solid line.
pub(crate) fn separator(ctx: &egui::Context, theme: &Theme, panel_id: &'static str, attack_pulse: bool, realm: Option<Color32>) {
    use crate::gui::theme::anim;
    if theme.nav_separator_animation == anim::OFF { return; }

    ctx.root_ui(|root| egui::Panel::top(panel_id)
        .frame(Frame::NONE.fill(theme.bg_primary()).inner_margin(0.0))
        .exact_size(theme.nav_separator_height)
        .show_separator_line(false)
        .show(root, |ui| {
            let time = menu_time(ui.ctx(), attack_pulse);
            // Separator's "fallback" solid color is the accent — that's the
            // single color used when SOLID is selected or animations off.
            let fallback = realm.unwrap_or(theme.accent());
            let color = if realm.is_some() && !(attack_pulse && theme.animations_enabled) {
                fallback
            } else if theme.animations_enabled
                && theme.nav_separator_animation != anim::SOLID
            {
                separator_color(theme, time, attack_pulse, fallback)
            } else if attack_pulse && theme.animations_enabled {
                // Honor attack indicator even in SOLID mode for safety.
                channeling_color(theme, time, attack_pulse, fallback)
            } else {
                fallback
            };
            let rect = ui.max_rect();
            ui.painter().rect_filled(rect, CornerRadius::ZERO, color);
        }));
}

/// Like `channeling_color` but reads `nav_separator_animation` instead of
/// `nav_active_border_animation`. Lets the separator pick a different style
/// from the active button border (e.g. solid separator + RGB borders).
fn separator_color(theme: &Theme, time: f32, attack_pulse: bool, fallback: Color32) -> Color32 {
    use crate::gui::theme::anim;
    if attack_pulse {
        return channeling_color(theme, time, attack_pulse, fallback);
    }
    let speed = theme.nav_separator_animation_speed.max(0.0);
    match theme.nav_separator_animation {
        anim::OFF => fallback,
        anim::SOLID => fallback,
        anim::RGB_CYCLE => {
            let hue = (time * 0.3 * speed) % 1.0;
            hsv_to_rgb(hue.rem_euclid(1.0), 0.9, 1.0)
        }
        anim::PULSE => {
            let t = (time * 2.0 * speed).sin() * 0.5 + 0.5;
            let v = 0.4 + 0.6 * t;
            // theme-exempt: brightness modulation of fallback color.
            Color32::from_rgb(
                (fallback.r() as f32 * v) as u8,
                (fallback.g() as f32 * v) as u8,
                (fallback.b() as f32 * v) as u8,
            )
        }
        _ => fallback,
    }
}

#[cfg(test)]
#[path = "escape_menu_tests.rs"]
mod tests;
