//! What a person chose about the top menu, and the room they last had open on each server
//! (2026-11-30; docs/design/navigation-redesign.md sections 2, 4 and 10).
//!
//! - **How buttons show** (`display`): icon and words, icon only, words only. The Menu's last
//!   chapter sets it with three radio buttons (the operator: "the 3 toggles listed with text"); the
//!   two rows' Aa button still cycles it on a computer until the sweep (rung 7) removes that button.
//! - **The breadcrumb's separator** (`separator`): an id from `data/gui/navigation.json`'s
//!   `breadcrumb.separators`; empty means the file's default, the middle dot (question 1, decided
//!   2026-11-30 by the orchestrator on the operator's "get that menu fixed").
//! - **Which top bar** (`top_bar`): `None` is this device's own: the Menu and breadcrumb on a phone,
//!   the two rows on a computer (question 2, decided the same day the same way). Choosing one keeps
//!   it on this device. The third, the four corners (docs/design/navigation-redesign.md 13.8, rung 1,
//!   2026-12-14): a phone keeps the one-row bar and the Menu page (13.6), so there a corners choice
//!   draws the bar ([`top_bar`]) with the realms in their colours ([`realms_on`], 13.21).
//! - **The last room on each server** (`last_rooms`): what Chat opens after a restart (question 6,
//!   decided the same day: "a small per-server saved field"). Only a room the server listed is kept,
//!   never a conversation, a group or the scratchpad (those are never in the server's room list), so
//!   no key of a person you talk to is ever written here. A room kept from last time is only tried:
//!   when the server's room list comes and it is not in it (deleted, or closed to you), Chat opens
//!   #global and the kept room is forgotten ([`remember_room`]).
//!
//! All of it is saved in config.json (config.rs) and read back at start; nothing here is a cache.

use std::collections::BTreeMap;

use crate::gui::navigation::Menu;
use crate::gui::{GuiState, NavDisplayMode};

/// Which top bar a person chose.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TopBar {
    /// One row: Back, Forward, the Menu button, the breadcrumb, the bell (pages/menu/bar.rs).
    Menu,
    /// The two rows of docs/design/navigation.md (pages/escape_menu.rs).
    Rows,
    /// The four corners (pages/menu/corners.rs): Life, System, Play and Society in the window's
    /// corners, the one-row bar between the top two. A computer's only.
    Corners,
}

/// The top menu's saved choices (`GuiState.shell.nav`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NavPrefs {
    pub display: NavDisplayMode,
    /// How the four corners' own buttons show (13.23): their icons alone unless chosen otherwise, the
    /// operator's pick of the two pictures (2026-12-21: "I actually like the one with the with small
    /// texture"). `None` is that default; "How buttons show" sets it while the corners are on.
    pub corner_display: Option<NavDisplayMode>,
    /// The breadcrumb's separator by id; empty is the file's default.
    pub separator: String,
    /// The top bar chosen; `None` is this device's own ([`menu_bar_on`]).
    pub top_bar: Option<TopBar>,
    /// The last room open on each server: its address normalised (`norm_server_url`) to the room's id.
    /// reuse: not a reuse of anything built, a choice saved in config.json (question 6), the source itself.
    pub last_rooms: BTreeMap<String, String>,
    /// The room opened from `last_rooms` at start or on a switch, until the server's room list says
    /// whether it is still there. For the run only, never saved.
    pub restoring: Option<String>,
    /// The realm whose table of contents the Menu page shows, by id: set by a corner, cleared by the
    /// Menu button (every page). For the run only, never saved.
    pub realm: Option<String>,
}

/// How the corners' buttons show ([`NavPrefs::corner_display`]): the choice, else the icons alone.
pub fn corner_display(choice: Option<NavDisplayMode>) -> NavDisplayMode {
    choice.unwrap_or(NavDisplayMode::IconOnly)
}

/// The top bar in force: the choice, else this device's own (the one-row bar on a phone, the two
/// rows on a computer); the four corners only on a computer.
pub fn top_bar(choice: Option<TopBar>, phone: bool) -> TopBar {
    match choice {
        Some(TopBar::Corners) if phone => TopBar::Menu,
        Some(b) => b,
        None if phone => TopBar::Menu,
        None => TopBar::Rows,
    }
}

/// Whether the one-row bar (the Menu and breadcrumb) shows: with the bar chosen, or the corners (the
/// bar between the top two), or a phone's own.
pub fn menu_bar_on(choice: Option<TopBar>, phone: bool) -> bool {
    top_bar(choice, phone) != TopBar::Rows
}

/// Whether the four corners show (a computer that chose them).
pub fn corners_on(choice: Option<TopBar>, phone: bool) -> bool {
    top_bar(choice, phone) == TopBar::Corners
}

/// Whether the four realms wear their colours: the corners chosen, on any device. On a computer that is
/// the corners themselves; a phone keeps the one-row bar and the Menu page (13.6) and shows the corners
/// partly (13.21, the operator, 2026-12-19: "Let's commit to the coloring on pages, even when using the
/// mobile menu so the four corners is at least partly on the web"): the Menu page opens on the four
/// realms as buttons in the corners' order (mod.rs `realm_grid`), the page's realm colour runs along
/// the screen's edges and under the bar (corners.rs `tint`, `line`).
pub fn realms_on(choice: Option<TopBar>) -> bool {
    choice == Some(TopBar::Corners)
}

/// The separator's character: the chosen one when the file has it, else the file's default (a
/// choice saved by a version whose list had another is not an error, it is the default).
pub fn separator_text<'a>(menu: &'a Menu, chosen: &str) -> &'a str {
    let b = &menu.file.breadcrumb;
    b.separators
        .iter()
        .find(|s| s.id == chosen)
        .or_else(|| b.separators.iter().find(|s| s.id == b.default_separator))
        .map_or("\u{b7}", |s| s.text.as_str())
}

/// The separator's id in force: the chosen one when the file has it, else the default.
pub fn separator_id<'a>(menu: &'a Menu, chosen: &str) -> &'a str {
    let b = &menu.file.breadcrumb;
    b.separators.iter().find(|s| s.id == chosen).map_or(b.default_separator.as_str(), |s| s.id.as_str())
}

/// Once a frame (gui/history.rs `frame`): note the room open now as this server's last, when the
/// server lists it and it is not noted already, and settle a room tried from last time once the
/// server's room list is here. True when something to save changed (`settings_dirty` is then set,
/// and the frame's end saves the config as every setting does). Cheap: one look along the room list.
pub fn remember_room(state: &mut GuiState) -> bool {
    let server = state.active_server();
    if server.is_empty() {
        return false;
    }
    if let Some(tried) = state.shell.nav.restoring.clone() {
        // The room list comes after the sign-in; until then nothing is known about the room.
        if state.chat.chat_channels.is_empty() {
            return false;
        }
        state.shell.nav.restoring = None;
        if state.chat.chat_active_channel == tried && !state.chat.chat_channels.iter().any(|c| c.id == tried) {
            state.chat.chat_active_channel = humanity_protocol::chat_access::MAIN_CHANNEL.to_string();
            state.chat.history_fetched = false;
            state.shell.nav.last_rooms.remove(&server);
            state.prefs.settings_dirty = true;
            return true;
        }
    }
    let open = &state.chat.chat_active_channel;
    if !state.chat.chat_channels.iter().any(|c| &c.id == open) || state.shell.nav.last_rooms.get(&server) == Some(open) {
        return false;
    }
    state.shell.nav.last_rooms.insert(server, open.clone());
    state.prefs.settings_dirty = true;
    true
}

/// The room to open on `server_url` when the app dials it afresh (start, a switch to a server with
/// no parked link): the one kept for it, marked as tried, else #global.
pub fn room_to_open(state: &mut GuiState, server_url: &str) -> String {
    match state.shell.nav.last_rooms.get(&crate::gui::pages::chat::norm_server_url(server_url)).cloned() {
        Some(room) => {
            state.shell.nav.restoring = Some(room.clone());
            room
        }
        None => {
            state.shell.nav.restoring = None;
            humanity_protocol::chat_access::MAIN_CHANNEL.to_string()
        }
    }
}

/// At start, after the config is applied (config.rs): open the room kept for the server the app
/// will dial.
pub fn restore_room(state: &mut GuiState) {
    let server = state.active_server();
    if server.is_empty() {
        return;
    }
    state.chat.chat_active_channel = room_to_open(state, &server);
}
