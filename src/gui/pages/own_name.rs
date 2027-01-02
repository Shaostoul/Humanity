//! The name you go by on each server, in the desktop app (2026-12-21, GitHub #87 and #89;
//! docs/design/accounts-on-a-server.md 2.7). The server holds the name and tells every app of yours
//! (`my_name`), at sign-in and after a change; this keeps each server's word, asks for a change
//! (Settings > Account, on every server the app is connected to) and says what each one answered.
//! The website's twins are web/chat/chat-my-name.js and web/pages/settings-account.js.
//!
//! Until now the app only ever OFFERED a name, by signing in again with it: a second device with the
//! old name saved undid a change, and a name somebody else had turned this person into
//! "DesktopUser_" and digits, saved for good.

use std::collections::HashMap;

use egui::RichText;
use humanity_core::i18n::t;
use humanity_protocol::names;
use serde_json::Value;

use super::own_profile::current_server;
use crate::gui::pages::chat::{norm_server_url, server_display_name};
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Hint};
use crate::gui::{AppVoice, Arg, GuiState, Relayed};
use crate::relay::handlers::live_conns::is_placeholder_name;
use crate::voice_key;

pub(crate) mod first_run;

/// What the servers say this person's name is, and the change being asked for. Part of
/// `OwnProfile`, so another identity starts with none of it. Servers are by normalised address.
#[derive(Default)]
pub struct OwnName {
    /// Each server's own word: the name there, or None for no name yet.
    here: HashMap<String, Option<String>>,
    /// The name each server would not take at a sign-in: not offered there again while the app runs.
    refused: HashMap<String, String>,
    /// What came of the last name asked for in Settings, by server.
    said: HashMap<String, Said>,
    /// What is typed in Settings and not taken yet.
    typed: Option<String>,
    /// The name typed beside Connect, until the server says who this is.
    entered: Option<String>,
    /// Whether a /nick was typed in the chat, whose answer is then said there even when it is a no.
    asked_in_chat: bool,
    /// The first run's question about the name in its box.
    asking: first_run::Asking,
}

struct Said {
    words: AppVoice,
    no: bool,
    waiting: bool,
}

/// The name to offer `url` at a sign-in: the one this app keeps, unless it is none a server takes or
/// that server has refused it; then no name, and the person is signed in without one.
pub(crate) fn offered(gs: &GuiState, url: &str) -> String {
    let name = names::tidy(&gs.profile.user_name);
    let refused = gs.profile.own_profile.name.refused.get(&norm_server_url(url)).is_some_and(|r| names::same(r, &name));
    if refused || names::check(&name).is_err() { String::new() } else { name }
}

/// The name this person goes by on `url`, as that server last said it; None with none, or before it
/// has said.
pub(crate) fn on_server(gs: &GuiState, url: &str) -> Option<String> {
    gs.profile.own_profile.name.here.get(&norm_server_url(url)).cloned().flatten()
}

/// The name a background link is signed in under: the server's word, else the one it offered.
pub(crate) fn on_link(gs: &GuiState, ci: usize) -> String {
    let conn = &gs.chat.connections[ci];
    on_server(gs, &conn.url).unwrap_or_else(|| conn.ws.as_ref().map(|w| w.user_name().to_string()).unwrap_or_default())
}

/// Connect was pressed with the name in the box beside it: the name to offer, even one that server
/// refused before. If it knows this person by another, the chat says so.
pub(crate) fn entered(gs: &mut GuiState) -> String {
    let server = current_server(gs);
    gs.profile.own_profile.name.refused.remove(&server);
    let name = offered(gs, &server);
    gs.profile.own_profile.name.entered = Some(name.clone()).filter(|n| !is_placeholder_name(n));
    name
}

/// A /nick went to the server from the chat.
pub(crate) fn asked_in_chat(gs: &mut GuiState) {
    gs.profile.own_profile.name.asked_in_chat = true;
}

/// The app is on another server now: the name shown as this person's own is the one there.
pub(crate) fn show_current(gs: &mut GuiState) {
    if let Some(name) = on_server(gs, &current_server(gs)) {
        if gs.profile.user_name != name {
            gs.profile.user_name = name;
            gs.prefs.settings_dirty = true; // kept: it is the one a new server is offered
        }
    }
}

/// `url` says who this person is there (`my_name`), on the socket of the server the app is on or on a
/// background link.
pub(crate) fn on_my_name(gs: &mut GuiState, url: &str, val: &Value) {
    let word = |k: &str| val.get(k).and_then(Value::as_str).filter(|s| !s.is_empty()).map(str::to_string);
    let (name, was, asked, refused) = (word("name"), word("was"), word("asked"), word("refused"));
    let close_to = word("close_to");
    let server = norm_server_url(url);
    let active = server == current_server(gs);
    let own = &mut gs.profile.own_profile.name;
    own.here.insert(server.clone(), name.clone());
    if name.is_some() {
        own.refused.remove(&server);
    }
    let words = answer(name.as_deref(), was.as_deref(), asked.is_some(), refused.as_deref(), close_to.as_deref());
    // Settings: what it asked, answered; and a change made anywhere else replaces an older answer.
    if own.said.get(&server).is_some_and(|s| s.waiting) || was.is_some() {
        own.said.insert(server, Said { words: words.clone(), no: refused.is_some(), waiting: false });
    }
    if !active {
        return;
    }
    if refused.is_none() && asked.is_some() {
        own.typed = None; // taken: the box shows the name again
    }
    let entered = own.entered.take();
    let in_chat = if asked.is_some() { std::mem::take(&mut own.asked_in_chat) } else { false };
    let news = match (&asked, &was) {
        (_, Some(_)) => Some(words),
        (Some(_), None) => in_chat.then_some(words),
        (None, None) => name
            .as_deref()
            .filter(|n| entered.as_deref().is_some_and(|e| !names::same(e, n)))
            .map(|n| AppVoice::say(voice_key!("names.known_as"), &[("name", Arg::Name(&Relayed::new(n)))])),
    };
    if let Some(words) = news {
        crate::engine::friend_code::system_line(gs, words);
    }
    show_current(gs);
}

/// What a `my_name` says, in the app's words.
fn answer(name: Option<&str>, was: Option<&str>, asked: bool, refused: Option<&str>, close_to: Option<&str>) -> AppVoice {
    if let (Some("alike"), Some(theirs)) = (refused, close_to) {
        return AppVoice::say(voice_key!("names.refused.alike"), &[("name", Arg::Name(&Relayed::new(theirs)))]);
    }
    if let Some(why) = refused {
        return AppVoice::say(
            match why {
                "form" => voice_key!("names.refused.form"),
                "held" => voice_key!("names.refused.held"),
                "locked" => voice_key!("names.refused.locked"),
                "mixed" => voice_key!("names.refused.mixed"),
                "reserved" => voice_key!("names.refused.reserved"),
                "taken" => voice_key!("names.refused.taken"),
                "too_many" => voice_key!("names.refused.too_many"),
                "too_often" => voice_key!("names.refused.too_often"),
                _ => voice_key!("names.refused.fault"),
            },
            &[],
        );
    }
    let Some(name) = name.map(Relayed::new) else { return AppVoice::say(voice_key!("names.none_here"), &[]) };
    match was.map(Relayed::new) {
        Some(was) => AppVoice::say(voice_key!("names.changed"), &[("name", Arg::Name(&name)), ("was", Arg::Name(&was))]),
        None if asked => AppVoice::say(voice_key!("names.same"), &[("name", Arg::Name(&name))]),
        None => AppVoice::say(voice_key!("names.first"), &[("name", Arg::Name(&name))]),
    }
}

/// The server the app is on would not sign this person in under the name offered (`name_taken`, with
/// its words): the app keeps its name and signs in there without one, so they can choose another.
/// Refused with no name offered (a ban), it stops, with the server's words on the status line.
pub(crate) fn refused_at_sign_in(gs: &mut GuiState, said: &str) {
    let offered = gs.chat.ws_client.as_ref().map(|c| c.user_name().to_string()).unwrap_or_default();
    if let Some(client) = gs.chat.ws_client.as_mut() {
        client.disconnect();
    }
    gs.chat.ws_client = None;
    gs.chat.ws_identified = false;
    gs.chat.ws_status = said.to_string();
    crate::engine::friend_code::server_line(gs, said);
    if offered.is_empty() {
        gs.chat.ws_manually_disconnected = true;
        return;
    }
    let server = current_server(gs);
    gs.profile.own_profile.name.entered = None;
    gs.profile.own_profile.name.refused.insert(server, offered.clone());
    let words = AppVoice::say(voice_key!("names.refused_at_sign_in"), &[("name", Arg::Name(&Relayed::new(offered)))]);
    crate::engine::friend_code::system_line(gs, words);
    // The next frame's auto-connect dials it again (gui/connections.rs `may_auto_connect`).
    gs.chat.ws_reconnect_timer = 0.0;
    gs.chat.ws_reconnect_attempts = 0;
}

/// The same on a background link: true when it may be dialled again, without a name.
pub(crate) fn refused_on_link(gs: &mut GuiState, ci: usize) -> bool {
    let conn = &gs.chat.connections[ci];
    let offered = conn.ws.as_ref().map(|w| w.user_name().to_string()).unwrap_or_default();
    let again = !offered.is_empty();
    if again {
        gs.profile.own_profile.name.refused.insert(conn.url.clone(), offered);
    }
    again
}

/// Every server this app is signed in to: the one it is on, then the background links.
fn signed_in(gs: &GuiState) -> Vec<String> {
    let mut all = Vec::new();
    if gs.chat.ws_identified && gs.chat.ws_client.as_ref().is_some_and(|c| c.is_connected()) {
        all.push(current_server(gs));
    }
    all.extend(gs.chat.connections.iter().filter(|c| c.identified && c.ws.as_ref().is_some_and(|w| w.is_connected())).map(|c| c.url.clone()));
    all
}

/// Save pressed, or Enter in the box: every server the app is signed in to is asked, since each holds
/// its own names. With none, the name is kept as the one to offer.
fn save(gs: &mut GuiState) {
    let typed = gs.profile.own_profile.name.typed.clone().unwrap_or_else(|| gs.profile.user_name.clone());
    let name = names::tidy(&typed);
    // Step F's recovery-phrase guard, on what was typed: a name holding the phrase goes nowhere.
    if crate::engine::warnings::guard_stops(gs, &[&typed, &name]) {
        gs.profile.own_profile.name.typed = None;
        return;
    }
    let servers = signed_in(gs);
    // What the name itself can say is said here; only the server knows who holds it.
    let refused = names::check(&name).err().map(names::Refusal::word);
    let mut said = HashMap::new();
    for server in &servers {
        let (words, no, waiting) = if refused.is_some() {
            (answer(None, None, true, refused, None), true, false)
        } else if !gs.profile.own_profile.name.here.contains_key(server) {
            (AppVoice::say(voice_key!("names.older_server"), &[]), true, false) // it says no names, so it takes none
        } else {
            let frame = serde_json::json!({ "type": "name_change", "name": name }).to_string();
            let link = gs.chat.connections.iter().find(|c| c.url == *server).and_then(|c| c.ws.as_ref());
            if let Some(ws) = if *server == current_server(gs) { gs.chat.ws_client.as_ref() } else { link } {
                ws.send(&frame);
            }
            (AppVoice::say(voice_key!("names.asking"), &[]), false, true)
        };
        said.insert(server.clone(), Said { words, no, waiting });
    }
    if servers.is_empty() {
        let words = if refused.is_none() {
            gs.profile.user_name = name.clone();
            gs.prefs.settings_dirty = true;
            AppVoice::say(voice_key!("names.kept"), &[])
        } else {
            answer(None, None, true, refused, None)
        };
        said.insert(String::new(), Said { words, no: refused.is_some(), waiting: false });
    }
    gs.profile.own_profile.name.said = said;
    gs.profile.own_profile.name.typed = Some(name);
}

/// Settings > Account: the name box with Save, what it is for, and each server's word on it.
pub(crate) fn draw(ui: &mut egui::Ui, theme: &Theme, gs: &mut GuiState) {
    widgets::settings_row(ui, theme, t("settings.account.display_name"), |ui| {
        let mut typed = gs.profile.own_profile.name.typed.clone().unwrap_or_else(|| gs.profile.user_name.clone());
        let field = crate::gui::visible_area::add_kept(ui, egui::TextEdit::singleline(&mut typed).desired_width(200.0)).hint("settings.account.display_name_hint");
        if field.changed() {
            gs.profile.own_profile.name.typed = Some(typed);
        }
        let enter = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        if widgets::Button::secondary(t("common.save")).hint("settings.account.display_name_save_hint").show(ui, theme) || enter {
            save(gs);
        }
    });
    let hint = gs.prefs.settings.hint_display;
    widgets::setting_hint(ui, theme, hint, t("names.settings_note"));
    let lines = words_by_server(gs);
    let several = lines.len() > 1;
    for (server, words, no) in lines {
        ui.horizontal_wrapped(|ui| {
            if several {
                ui.label(RichText::new(server_display_name(&server)).size(theme.font_size_small).color(theme.text_primary()).strong());
            }
            ui.label(RichText::new(words).size(theme.font_size_small).color(if no { theme.danger() } else { theme.text_muted() }));
        });
    }
}

/// What each server says, in the order [`signed_in`] gives them: the answer to the last name asked
/// for, else the name there. The last of the three is true for a no.
fn words_by_server(gs: &GuiState) -> Vec<(String, String, bool)> {
    let own = &gs.profile.own_profile.name;
    let mut lines: Vec<_> = signed_in(gs)
        .into_iter()
        .filter_map(|server| {
            let (words, no) = match own.said.get(&server) {
                Some(said) => (said.words.text().to_string(), said.no),
                None => (answer(own.here.get(&server)?.as_deref(), None, false, None, None).text().to_string(), false),
            };
            Some((server, words, no))
        })
        .collect();
    if lines.is_empty() {
        lines.extend(own.said.get("").map(|s| (String::new(), s.words.text().to_string(), s.no)));
    }
    lines
}

#[cfg(test)]
#[path = "own_name_tests.rs"]
mod tests;
