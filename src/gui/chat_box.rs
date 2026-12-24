//! THE CHAT BOX (docs/design/navigation-redesign.md 13.17, 2026-12-18): the chat in a box at the
//! bottom right of every page but Chat, opened by the button where the notices bell was. The
//! operator, 2026-12-18, verbatim:
//!
//! "We need to work on the society tab. I think the bell should just open chat. Notifications can be
//! a channel in the chat, like the scratch pad and what not. That way things are in predictable
//! locations. Then we could just have a resizable box appear for the chat at the bottom right. Like
//! the button expands. The top left of the box remains the chat icon but when expanded it collapses
//! the chat window. This way the chat window can look the same in the society window too and all
//! other pages. Then when you expand chat and are on the life page the vignette could change. The
//! chat would have the blue facing inwards to the chat and the red of life would adjust to the edge
//! of the expanded chat.
//!
//! I'm not liking how the current chat line spans the full width of the window."
//!
//! So, in place of the chat footer's line across the whole window (gui/bottom_strip/chat_footer.rs,
//! 2026-11-15 to 2026-12-18) and the bell's panel (gui/notice_panel.rs, 2026-10-31 to 2026-12-18):
//!
//! - **The button** ([`button`], widgets/chat_button.rs) stands where the bell stood: on its band at
//!   the end of Society's corner with the four corners, beside help in the two rows, at the corner
//!   in the one-row bar. Its pill counts the notices not opened yet, its dot the unread
//!   conversations; with the four corners the bell beside the WIP badge has the count (13.28,
//!   pages/menu/bell.rs, whose press opens the box at the Notices: [`press_bell`]). Pressed on a page it opens the box, and again closes it; on the
//!   Chat page, where the whole page is the chat, it goes back to the page you were on; on a phone,
//!   whose screen holds no box beside a page, it opens the Chat page. The keymap's `chat_box`
//!   (data/keybinds.toml, Alt+C as shipped) presses it.
//! - **The box** ([`draw`]) stands on the bottom bar (or the warning, with the two rows), its right
//!   edge on the window's, from the button's corner up and to the left: "Like the button expands".
//!   Its top-left corner is the chat icon, lit, and pressing it closes the box: "The top left of the
//!   box remains the chat icon but when expanded it collapses the chat window". Drag its top edge or
//!   its left edge to resize it, between [`MIN_WIDTH`] by [`MIN_HEIGHT`] and the room above the
//!   bottom bar under the top menu; its size and whether it is open are kept in config.json
//!   (`chat_box`).
//! - **It is the chat, not a second one**: its rooms list is the Chat page's own
//!   (`left_panel::draw_left_panel`), beside the conversation from [`ROOMS_BESIDE`] wide and behind
//!   its Rooms button when narrower (the phone's way); the conversation is the Chat page's own
//!   (`chat::draw_open`: the rows, the box you type in with its tools, a DM's notices), and so are
//!   the windows its controls open (`chat::windows`: a person's card, Search, the pins, the help,
//!   the file picker). The Notices are a place in that list (pages/chat/notices.rs), so the bell's
//!   panel needed no box of its own. Open in Chat opens the whole page; the box is not drawn there.
//! - **The tint splits round it** (pages/menu/corners.rs `tint`): with the four corners, the page's
//!   realm colour runs to the box's edge instead of the window's, and inside the box the chat's realm
//!   colour (Society's blue) faces inward from its edges.
//!
//! THE LAYER: the footer's (gui/layers.rs, 30): over the page, under the page's own windows, the top
//! menu's drop-downs and every popup.
//!
//! COST: closed, nothing but the button. Open, what the Chat page costs for the same rows and box
//! (it draws the same code), in a box: the rooms list when it shows, the rows, the composer. It reads
//! no file and asks for no repaint of its own; an idle app stays idle.

use egui::{Id, Rect, RichText, Sense, Stroke, UiBuilder, Vec2};
use serde::{Deserialize, Serialize};

use crate::gui::layers::{self, Layer};
use crate::gui::pages::chat::{self, composer::Place};
use crate::gui::pages::escape_menu as em;
use crate::gui::pages::menu::corners;
use crate::gui::theme::Theme;
use crate::gui::widgets::chat_button::{self, Shown};
use crate::gui::widgets::{self, Hint};
use crate::gui::{GuiPage, GuiState, How};
use humanity_core::i18n::{t, tf};

/// The box's size until the person drags it, in points.
pub const DEFAULT_WIDTH: f32 = 440.0;
pub const DEFAULT_HEIGHT: f32 = 480.0;
/// The least the box may be dragged to: a few messages and the box you type in.
pub const MIN_WIDTH: f32 = 320.0;
pub const MIN_HEIGHT: f32 = 240.0;
/// The most of the window's width it may take.
pub const MAX_WIDTH_SHARE: f32 = 0.9;
/// From this width the rooms list stands beside the conversation; narrower, behind Rooms.
pub const ROOMS_BESIDE: f32 = 600.0;
/// The rooms list's share of a wide box, and its bounds (the Chat page's rail's own, about).
const ROOMS_SHARE: f32 = 0.34;
const ROOMS_MIN: f32 = 170.0;
const ROOMS_MAX: f32 = 280.0;
/// How far either side of an edge a drag takes it.
const GRIP: f32 = 4.0;
/// Kept free between the top menu and the box at its tallest.
const TOP_GAP: f32 = 8.0;

/// The box's Area, by egui id.
const BOX_ID: &str = "hos_chat_box";
/// The button's Area, by egui id.
const BUTTON_ID: &str = "hos_chat_button";
/// "The rooms list shows in place of the conversation" in a narrow box, in egui's memory for the run.
const ROOMS_SHOWN_ID: &str = "hos_chat_box_rooms";

/// Whether the box is open, and its size (config.json `chat_box`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatBox {
    #[serde(default)]
    pub open: bool,
    #[serde(default = "default_width")]
    pub width: f32,
    #[serde(default = "default_height")]
    pub height: f32,
}

fn default_width() -> f32 {
    DEFAULT_WIDTH
}

fn default_height() -> f32 {
    DEFAULT_HEIGHT
}

impl Default for ChatBox {
    fn default() -> Self {
        ChatBox { open: false, width: DEFAULT_WIDTH, height: DEFAULT_HEIGHT }
    }
}

/// config.json's `chat_box`, read leniently: a record this build cannot read is the default, and
/// never makes the whole file fail to load; a size that is not a number is the default size.
pub fn read_kept<'de, D: serde::Deserializer<'de>>(d: D) -> Result<ChatBox, D::Error> {
    let v = serde_json::Value::deserialize(d)?;
    let mut b: ChatBox = serde_json::from_value(v).unwrap_or_default();
    if !b.width.is_finite() {
        b.width = DEFAULT_WIDTH;
    }
    if !b.height.is_finite() {
        b.height = DEFAULT_HEIGHT;
    }
    Ok(b)
}

/// Whether the button shows: every page with the top menu (not the world, not the title screen).
fn button_shows(page: GuiPage) -> bool {
    !matches!(page, GuiPage::None | GuiPage::Title)
}

/// Whether the box may stand on this page: a page with the top menu, not the Chat page (the whole
/// page is the chat there).
pub(crate) fn on_page(page: GuiPage) -> bool {
    button_shows(page) && page != GuiPage::Chat
}

/// Whether the box draws this frame: open, on a page it stands on, on a computer.
pub(crate) fn shows(state: &GuiState) -> bool {
    state.chat.chat_box.open && on_page(state.shell.active_page) && !humanity_core::platform::device::phone()
}

/// The room the box may take: under the top menu, above the bottom strip (the four corners' bottom
/// bar, the warning, the update line), the whole width.
fn room(ctx: &egui::Context, theme: &Theme) -> Rect {
    let mut r = crate::gui::bottom_strip::room_above(ctx);
    r.min.y += em::rows_height(ctx, theme) + TOP_GAP;
    r
}

/// The box's rect: its kept size held inside the room (never smaller than the least, unless the
/// room itself is), its right edge on the window's, its bottom on the strip. A pure function of the
/// window, the strip's height this frame and the kept size, so the tint (corners.rs) and the box
/// agree on it.
pub fn place(room: Rect, width: f32, height: f32) -> Rect {
    let max_w = (room.width() * MAX_WIDTH_SHARE).max(MIN_WIDTH.min(room.width()));
    let max_h = room.height().max(0.0);
    let w = width.clamp(MIN_WIDTH.min(max_w), max_w);
    let h = height.clamp(MIN_HEIGHT.min(max_h), max_h);
    Rect::from_min_max(egui::pos2(room.right() - w, room.bottom() - h), room.right_bottom())
}

/// The box's rect this frame, when it [`shows`].
pub fn rect(ctx: &egui::Context, theme: &Theme, state: &GuiState) -> Option<Rect> {
    shows(state).then(|| place(room(ctx, theme), state.chat.chat_box.width, state.chat.chat_box.height))
}

/// How many conversations have messages not read yet: the Chat page's unread marks (the active
/// server's rooms and conversations, and each other signed-in server's), read as they are.
pub(crate) fn unread_count(state: &GuiState) -> usize {
    let norm = chat::norm_server_url;
    let here = norm(&state.chat.connected_server_url);
    let mine = state.chat.chat_channels.iter().filter(|c| c.unread).count() + state.chat.chat_dms.iter().filter(|d| d.unread).count();
    let others: usize = state
        .chat.connections
        .iter()
        .filter(|c| norm(&c.url) != here)
        .map(|c| c.channels.iter().filter(|ch| ch.unread).count() + c.dms.iter().filter(|d| d.unread).count())
        .sum();
    mine + others
}

/// Open the box, or close it, and keep the choice.
pub fn open_or_close(state: &mut GuiState) {
    state.chat.chat_box.open = !state.chat.chat_box.open;
    state.save_settings();
}

/// What a press of the button does: on a phone, the Chat page (and back from it); on the Chat page,
/// back to the page you were on; anywhere else, open or close the box.
pub fn press(state: &mut GuiState) {
    let on_chat = state.shell.active_page == GuiPage::Chat;
    if on_chat {
        state.back();
    } else if humanity_core::platform::device::phone() {
        state.go(GuiPage::Chat, How::From);
    } else {
        open_or_close(state);
    }
}

/// Whether the Notices are what the chat shows this frame: on the Chat page, or in the box while it draws
/// (a narrow box showing its rooms list shows no conversation).
pub(crate) fn notices_show(ctx: &egui::Context, state: &GuiState) -> bool {
    let rooms = state.chat.chat_box.width < ROOMS_BESIDE && ctx.data(|d| d.get_temp::<bool>(Id::unique(ROOMS_SHOWN_ID))).unwrap_or(false);
    chat::notices::is(&state.chat.chat_active_channel) && (state.shell.active_page == GuiPage::Chat || shows(state) && !rooms)
}

/// What a press of the bell does (pages/menu/bell.rs, 13.28): the chat at the Notices, in the box on any
/// page but Chat and in the page itself there; with them on screen, the box closed, or back from Chat.
pub(crate) fn press_bell(ctx: &egui::Context, state: &mut GuiState) {
    if notices_show(ctx, state) {
        press(state);
        return;
    }
    chat::notices::open(state);
    ctx.data_mut(|d| d.insert_temp(Id::unique(ROOMS_SHOWN_ID), false));
    if state.shell.active_page != GuiPage::Chat && !shows(state) {
        open_or_close(state);
    }
}

/// How many notices not opened yet the chat button counts: with the four corners none, the bell beside the
/// WIP badge does (pages/menu/bell.rs), so the same number is not on two buttons.
fn counted(state: &GuiState) -> usize {
    if corners::on(state) { 0 } else { state.updates.notify.list.unseen() }
}

/// The button's hint for where it is pressed.
fn button_hint(state: &GuiState) -> &'static str {
    if state.shell.active_page == GuiPage::Chat {
        "chat_box.button_hint_chat"
    } else if humanity_core::platform::device::phone() {
        "chat_box.button_hint_phone"
    } else if corners::on(state) {
        "chat_box.button_hint_corners"
    } else {
        "chat_box.button_hint"
    }
}

/// The button, where the bell stood, on every page with the top menu (escape_menu.rs calls it after
/// the bars), and the key that presses it.
pub fn button(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    if !button_shows(state.shell.active_page) {
        return;
    }
    let key = humanity_core::input::bindings::GameAction::ChatBox;
    let keys = &state.prefs.keybinds;
    let pressed_key = ctx.input_mut(|i| {
        let before = i.events.len();
        i.events.retain(|e| !keys.egui_pressed(key, e));
        i.events.len() != before
    });
    let unseen = counted(state);
    let chats = unread_count(state);
    let open = shows(state) || state.shell.active_page == GuiPage::Chat;
    let label = chat_button::label_with(unseen, chats);
    let shown = Shown { unseen, chats, open, label: &label, hint: button_hint(state) };
    // With the four corners the button stands on a band of its own at the end of Society's corner
    // (docs/design/navigation-redesign.md 13.12), in its middle shade (13.26).
    let band = if corners::on(state) { corners::chat_band(ctx, theme) } else { None };
    // Part of the primary menu (layer 10, gui/layers.rs): drawn on its row, under any popup's shade.
    let area = layers::area(ctx, Id::unique(BUTTON_ID), Layer::Primary)
        // On the band, the Area is the band's middle, all of it taking the click (corners.rs
        // `band_rect`); else the corner slot beside help, placed from the screen and its size alone.
        .fixed_pos(band.map_or_else(|| em::chat_button_rect(ctx, theme, state).min, |b| corners::band_rect(&b).min))
        // The Area's own response senses hover only: egui's default for an Area is a click, which
        // made it a nameless Tab stop of its own beside the button (the top menu's a11y walk).
        .sense(Sense::hover())
        .show(ctx, |ui| {
            let size = em::corner_size(ctx, theme);
            let Some(band) = band else {
                return chat_button::chat_button(ui, theme, size, &shown);
            };
            // The band goes under the button; its edge turns white once the button says it is
            // hovered, and while the box is open.
            let p = ui.painter().with_clip_rect(ctx.content_rect());
            let under = p.add(egui::Shape::Noop);
            let hit = corners::band_rect(&band);
            let colour = corners::band_colour(theme, crate::gui::navigation::Corner::BottomRight);
            let resp = chat_button::chat_button_on(ui, theme, size, &shown, colour, hit.size(), corners::hint_spot(ctx, theme, hit));
            p.set(under, corners::band_shape(theme, &band, colour, resp.hovered() || open));
            resp
        });
    if area.inner.clicked() || pressed_key {
        press(state);
    }
}

/// The box, while it [`shows`]: drawn after the bottom strip (engine/frame_ui_run.rs), before the
/// tint that splits round it (corners.rs `tint`).
pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let Some(r) = rect(ctx, theme, state) else {
        return;
    };
    // What every view of the chat does first, as the Chat page does (chat.rs `before`).
    chat::before(ctx, theme, state, false);
    let icon = em::corner_size(ctx, theme);
    let header_h = icon + 2.0 * theme.spacing_xs;
    let edge = edge_colour(theme, state);
    layers::area(ctx, Id::unique(BOX_ID), Layer::Footer)
        .fixed_pos(r.min)
        // Exactly `r`: the first frame's size is the box's, never egui's default area (600 points
        // wide, which kept to the screen moved the Area left of the box, and the Area then measured
        // from there to the box's right edge, 600 wide for good: red in chat_box_tests.rs), and it is
        // never moved to keep it on the screen, since `place` already keeps it there.
        .default_size(r.size())
        .constrain(false)
        .sense(Sense::hover())
        .show(ctx, |ui| {
            // The whole box is the Area's, so egui sizes it exactly and takes the pointer over it.
            ui.allocate_rect(r, Sense::hover());
            ui.painter().rect_filled(r, 0.0, theme.bg_panel());
            resize(ui, theme, state, r, header_h);
            let header = Rect::from_min_max(r.min, egui::pos2(r.right(), r.top() + header_h));
            let body = Rect::from_min_max(egui::pos2(r.left(), header.bottom()), r.max);
            let wide = r.width() >= ROOMS_BESIDE;
            let rooms_id = Id::unique(ROOMS_SHOWN_ID);
            let mut rooms = !wide && ui.ctx().data(|d| d.get_temp::<bool>(rooms_id)).unwrap_or(false);
            let asked = ui.scope_builder(UiBuilder::new().max_rect(header), |ui| header_row(ui, theme, state, header, icon, wide, rooms)).inner;
            if asked.close {
                state.chat.chat_box.open = false;
                state.save_settings();
            }
            if asked.rooms {
                rooms = !rooms;
            }
            if asked.open_page {
                state.go(GuiPage::Chat, How::From);
            }
            let open_before = state.chat.chat_active_channel.clone();
            if wide {
                let w = (body.width() * ROOMS_SHARE).clamp(ROOMS_MIN, ROOMS_MAX);
                let list = Rect::from_min_max(body.min, egui::pos2(body.left() + w, body.bottom()));
                let conv = Rect::from_min_max(egui::pos2(list.right(), body.top()), body.max);
                rooms_list(ui, theme, state, list);
                ui.painter().vline(list.right(), list.y_range(), Stroke::new(1.0_f32, theme.border()));
                conversation(ui, theme, state, conv);
            } else if rooms {
                chat::clear_room_tapped(ui.ctx());
                rooms_list(ui, theme, state, body);
                // Picking a row opens it in the box, the one already open too (the phone's way).
                if chat::take_room_tapped(ui.ctx()) || state.chat.chat_active_channel != open_before {
                    rooms = false;
                }
            } else {
                conversation(ui, theme, state, body);
            }
            ui.ctx().data_mut(|d| d.insert_temp(rooms_id, rooms));
            // The box's edge over everything in it: the chat's realm colour with the four corners
            // (13.13's rule: what the tint runs along is edged in full colour), else the border.
            ui.painter().rect_stroke(r, 0.0, edge, egui::StrokeKind::Inside);
        });
    // The windows the box's controls open, as on the Chat page (chat.rs `windows`).
    chat::windows(ctx, theme, state, false);
}

/// What the header row asked for this frame.
#[derive(Default)]
struct Asked {
    close: bool,
    rooms: bool,
    open_page: bool,
}

/// The header: the chat icon in the box's top-left corner (lit; pressed, it closes the box), Rooms
/// in a narrow box, the open conversation's name, and at the right the other conversations unread
/// and Open in Chat.
fn header_row(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, header: Rect, icon: f32, wide: bool, rooms: bool) -> Asked {
    let mut asked = Asked::default();
    ui.painter().rect_filled(header, 0.0, theme.bg_sidebar_dark());
    let unseen = counted(state);
    let chats = unread_count(state);
    // The icon square, flush in the corner: the button the box grew from, lit while it is open.
    let corner = Rect::from_min_size(header.min, Vec2::splat(header.height()));
    let label = chat_button::label_with(unseen, chats);
    let close = ui
        .scope_builder(UiBuilder::new().max_rect(corner), |ui| {
            ui.centered_and_justified(|ui| chat_button::chat_button(ui, theme, icon, &Shown { unseen, chats, open: true, label: &label, hint: "chat_box.close_hint" }))
                .inner
        })
        .inner;
    asked.close = close.clicked();
    let rest = Rect::from_min_max(egui::pos2(corner.right() + theme.spacing_sm, header.top()), egui::pos2(header.right() - theme.spacing_sm, header.bottom()));
    ui.scope_builder(UiBuilder::new().max_rect(rest).layout(egui::Layout::right_to_left(egui::Align::Center)), |ui| {
        if widgets::Button::ghost(t("chat_box.open_in_chat")).hint("chat_box.open_in_chat_hint").show(ui, theme) {
            asked.open_page = true;
        }
        if chats > 0 {
            ui.add_space(theme.spacing_sm);
            ui.label(RichText::new(tf("chat_box.unread", &[("count", &chats.to_string())])).size(theme.font_size_small).color(theme.accent()))
                .hint("chat_box.unread_hint");
        }
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            if !wide && widgets::Button::secondary(t("chat_box.rooms")).hint("chat_box.rooms_hint").active(rooms).show(ui, theme) {
                asked.rooms = true;
            }
            let name = chat::video_dock::conversation_name(state, &state.chat.chat_active_channel);
            ui.add(widgets::emoji::Label::new(RichText::new(name).size(theme.font_size_body).strong().color(theme.text_primary())).truncate());
        });
    });
    asked
}

/// The Chat page's rooms list in `at`.
fn rooms_list(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, at: Rect) {
    ui.painter().rect_filled(at, 0.0, theme.bg_sidebar_dark());
    ui.scope_builder(UiBuilder::new().max_rect(at), |ui| {
        ui.set_clip_rect(at.intersect(ui.clip_rect()));
        chat::left_panel::draw_left_panel(ui, theme, state);
    });
}

/// What is open (a conversation, or the Notices) in `at`, as the Chat page draws it.
fn conversation(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, at: Rect) {
    ui.scope_builder(UiBuilder::new().max_rect(at), |ui| {
        ui.set_clip_rect(at.intersect(ui.clip_rect()));
        chat::draw_open(ui, theme, state, Place::Box);
    });
}

/// The box's two edges that take a drag: the top (taller or shorter) and the left (wider or
/// narrower), both but the icon's corner. The size is kept when the person lets go, the box held in
/// its room while dragged (a smaller window holds it smaller without forgetting the kept size).
fn resize(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, r: Rect, header_h: f32) {
    let top = Rect::from_min_max(egui::pos2(r.left() + header_h, r.top() - GRIP), egui::pos2(r.right(), r.top() + GRIP));
    let left = Rect::from_min_max(egui::pos2(r.left() - GRIP, r.top() + header_h), egui::pos2(r.left() + GRIP, r.bottom()));
    let up = ui
        .interact(top, Id::unique(BOX_ID).with("top"), Sense::drag())
        .on_hover_cursor(egui::CursorIcon::ResizeVertical)
        .hint("chat_box.resize_top_hint");
    let side = ui
        .interact(left, Id::unique(BOX_ID).with("left"), Sense::drag())
        .on_hover_cursor(egui::CursorIcon::ResizeHorizontal)
        .hint("chat_box.resize_left_hint");
    if up.dragged() {
        state.chat.chat_box.height = (r.height() - up.drag_delta().y).max(MIN_HEIGHT);
    }
    if side.dragged() {
        state.chat.chat_box.width = (r.width() - side.drag_delta().x).max(MIN_WIDTH);
    }
    if up.drag_stopped() || side.drag_stopped() {
        state.save_settings();
    }
    let lit = Stroke::new(2.0_f32, theme.accent());
    if up.hovered() || up.dragged() {
        ui.painter().hline(top.x_range(), r.top(), lit);
    }
    if side.hovered() || side.dragged() {
        ui.painter().vline(r.left(), left.y_range(), lit);
    }
}

/// The box's edge: the chat's realm colour at the theme's active width with the four corners, the
/// theme's border otherwise.
fn edge_colour(theme: &Theme, state: &GuiState) -> Stroke {
    match corners::on(state).then(|| corners::chat_colour(theme)).flatten() {
        Some(c) => Stroke::new(theme.nav_active_border_width, c),
        None => Stroke::new(crate::gui::theme::LINE, theme.border()),
    }
}

/// The colour a test reads for the box's edge.
#[cfg(test)]
pub(crate) fn edge_for_test(theme: &Theme, state: &GuiState) -> egui::Color32 {
    edge_colour(theme, state).color
}

#[cfg(test)]
#[path = "chat_box_tests.rs"]
mod tests;
