//! THE SERVERS ON THE GAME PAGE: which there are, whether this app talks to one right now, and what each says of itself
//! (its public `/api/server-info`: its name, its words, how many people are in its world, its rules). The character picker
//! names the server it goes into from here too.

use egui::RichText;
use humanity_core::i18n::{t, t_dyn, tf, tn};

use super::{fact, small};
use crate::gui::theme::Theme;
use crate::gui::widgets::cards;
use crate::gui::{GuiState, ServerInfo};

/// The row of the server the app is connected to right now while it is in no list of theirs (v0.775). The app connects to
/// `server_url` by itself for chat, and that live connection was shown nowhere: only saved servers were, so somebody who was
/// connected read "No servers yet". It is no saved server; [`row`] reads `server_url` for it. A server pairing made by the
/// probe's `{"pairing":"server"}` records it too (engine/save_slot.rs `enter_pairing_gui`).
pub(crate) const CONNECTED_SERVER_ID: &str = "__connected__";

/// A server in the list.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub id: String,
    pub name: String,
    pub url: String,
    /// The app talks to it right now, so its world can be entered: joining goes over that very connection.
    pub live: bool,
    /// It is the server this app belongs to at the moment, connected or coming back by itself.
    pub current: bool,
}

impl Row {
    /// Its address as a person writes it ("public.guide", "127.0.0.1:3210").
    pub fn address(&self) -> &str {
        self.url.trim_start_matches("https://").trim_start_matches("http://").trim_end_matches('/')
    }

    /// Where its answer is kept: the unsaved row's by its address too, since that row is whichever server the app is on now.
    fn kept_as(&self) -> String {
        if self.id == CONNECTED_SERVER_ID { format!("{CONNECTED_SERVER_ID}:{}", self.url) } else { self.id.clone() }
    }
}

fn same(a: &str, b: &str) -> bool {
    !a.is_empty() && a.trim_end_matches('/') == b.trim_end_matches('/')
}

fn connected(state: &GuiState) -> bool {
    state.chat.ws_client.as_ref().is_some_and(|c| c.is_connected())
}

/// The list: the server they are connected to first when it is in no list of theirs, then every saved one.
pub fn rows(state: &GuiState) -> Vec<Row> {
    let saved = &state.chat.chat_servers;
    let unsaved = connected(state) && !state.servers.server_url.is_empty() && !saved.iter().any(|s| same(&s.url, &state.servers.server_url));
    let ids = unsaved.then_some(CONNECTED_SERVER_ID).into_iter().chain(saved.iter().map(|s| s.id.as_str()));
    ids.filter_map(|id| row(state, id)).collect()
}

/// The row called `id`, None once it is gone from the list.
pub fn row(state: &GuiState, id: &str) -> Option<Row> {
    let saved = &state.chat.chat_servers;
    // The app puts the server it is signed in to in their list by itself (gui/connections.rs); from then on that is its row.
    let listed = if id == CONNECTED_SERVER_ID { saved.iter().find(|s| same(&s.url, &state.servers.server_url)) } else { saved.iter().find(|s| s.id == id) };
    let (id, name, url) = if let Some(s) = listed {
        let name = if s.name.trim().is_empty() { crate::gui::pages::chat::server_display_name(&s.url) } else { s.name.clone() };
        (s.id.as_str(), name, s.url.clone())
    } else if id == CONNECTED_SERVER_ID {
        (id, crate::gui::pages::chat::server_display_name(&state.servers.server_url), state.servers.server_url.clone())
    } else {
        return None;
    };
    let current = same(&url, &state.servers.server_url);
    Some(Row { id: id.to_string(), name, url, live: current && connected(state), current })
}

// ── What a server says of itself ──

/// How old a server's answer may get before the page asks again, seconds: its owner can change its rules, and whoever reads
/// "Peaceful" there has to be able to rely on it. Sooner with the reuse switch off (every frame would be a request a frame).
pub(crate) const KEPT_S: f32 = 30.0;
pub(crate) const KEPT_REUSE_OFF_S: f32 = 10.0;

/// Is a server's answer `age_s` seconds old (None: no answer yet) used as it is? `reuse` is `humanity_core::reuse::enabled()` at
/// the call (CLAUDE.md's reuse rule).
pub(crate) fn kept(reuse: bool, age_s: Option<f32>) -> bool {
    age_s.is_some_and(|a| a < if reuse { KEPT_S } else { KEPT_REUSE_OFF_S })
}

/// What `row` said last, None before its first answer. One that did not answer has `silent` set.
pub fn info<'a>(state: &'a GuiState, row: &Row) -> Option<&'a ServerInfo> {
    state.servers.server_info_cache.get(&row.kept_as())
}

/// Ask the servers of `rows` what they say of themselves, one at a time and each once its answer is old, and take in what came.
pub fn ask(state: &mut GuiState, rows: &[Row]) {
    take_answer(state);
    if state.servers.server_info_loader.is_some() {
        return;
    }
    let reuse = humanity_core::reuse::enabled();
    let old = |r: &&Row| !kept(reuse, info(state, r).map(|i| i.fetched_at.map_or(f32::MAX, |t| t.elapsed().as_secs_f32())));
    let Some(row) = rows.iter().find(old) else { return };
    let api = format!("{}/api/server-info", row.url.trim_end_matches('/'));
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let answer = || -> Result<ServerInfo, String> {
            let resp = crate::net::http::get(&api).call().map_err(|e| e.to_string())?;
            let body = resp.into_body().read_to_string().map_err(|e| e.to_string())?;
            serde_json::from_str(&body).map_err(|e| e.to_string())
        };
        let _ = tx.send(answer());
    });
    state.servers.server_info_loader = Some((row.kept_as(), rx));
}

/// Take in an answer that came.
pub(crate) fn take_answer(state: &mut GuiState) {
    use std::sync::mpsc::TryRecvError;
    let Some((id, rx)) = &state.servers.server_info_loader else { return };
    let (id, answer) = match rx.try_recv() {
        Ok(answer) => (id.clone(), answer),
        Err(TryRecvError::Disconnected) => (id.clone(), Err("fetch worker exited".to_string())),
        Err(TryRecvError::Empty) => return,
    };
    state.servers.server_info_loader = None;
    let known = state.servers.server_info_cache.entry(id).or_default();
    match answer {
        Ok(info) => *known = info,
        // What was known of it stays, but for its rules, which may have changed since.
        Err(_) => (known.rules, known.silent) = (None, true),
    }
    known.fetched_at = Some(std::time::Instant::now());
}

/// The one line of a server's card: how many are in its world, or why that is not known. With nobody in it, only that it runs:
/// "0 people" told a newcomer to go away.
pub fn line(state: &GuiState, row: &Row) -> String {
    match info(state, row) {
        None => t("game.asking").to_string(),
        Some(i) if i.silent => t("game.silent").to_string(),
        Some(i) if i.game_players == 0 => t("game.running").to_string(),
        Some(i) => tn("game.in_world", i.game_players as i64, &[("online", &i.users_online)]),
    }
}

/// What a person has to know of a server's rules before they join: whether other people's blows and shots can hurt them there,
/// and which preset it plays.
fn rules(ui: &mut egui::Ui, theme: &Theme, r: &crate::relay::storage::GameplayRules) {
    let name = crate::gui::pages::settings_gameplay::rules_name(r);
    ui.label(RichText::new(tf("game.rules", &[("rules", &name)])).size(theme.font_size_body).strong().color(theme.text_primary()));
    for brief in super::briefs(&r.levels) {
        small(ui, theme, t_dyn(&brief));
    }
}

/// What the gear on a server's card opens: what it says of itself, its rules, and the few facts behind them.
pub fn details(ui: &mut egui::Ui, theme: &Theme, state: &GuiState, row: &Row) {
    let Some(i) = info(state, row) else {
        small(ui, theme, t("game.asking"));
        return;
    };
    if i.silent {
        small(ui, theme, t("game.silent_long"));
    }
    if !i.description.trim().is_empty() {
        cards::prose(ui, theme, &i.description, theme.text_secondary());
        ui.add_space(theme.spacing_xs);
    }
    if let Some(r) = &i.rules {
        rules(ui, theme, r);
        ui.add_space(theme.spacing_xs);
    }
    fact(ui, theme, t("game.address"), row.address());
    if !i.silent {
        fact(ui, theme, t("game.people"), &tn("characters.members", i.member_count as i64, &[]));
        fact(ui, theme, t("game.version"), &i.version);
        fact(ui, theme, t("game.accord"), if i.accord_compliant { t("game.accord_yes") } else { t("game.accord_no") });
    }
}
