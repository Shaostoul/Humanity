//! A link that joins a server (2026-11-30, docs/design/mobile-pilot.md gap C10;
//! docs/design/notifications.md section 13).
//!
//! A village admin shares ONE link, `https://<their server>/join` (the website's join page,
//! web/pages/join.html, which works on any server that serves the website). On an Android phone
//! with the app, the page's "Open in the HumanityOS app" hands the app
//! `humanityos://join?server=<address>&name=<name>`; the router (src/links/mod.rs) checks it and
//! [`ask`] puts the question up: "Join <name>?", with the server's ADDRESS (the name comes from
//! the link, and anyone can write any name into a link; the address is what would be joined) and
//! what joining shows the server: the person's public key and their name.
//!
//! NOTHING CONNECTS WITHOUT THE PERSON'S YES ([`answer`]). Not now, or the dialog's close, forgets
//! the link. Join adds the server to the person's saved servers and switches to it, as the Chat
//! page's Add server and a server row's click do (`GuiState::switch_to_server`). During the first
//! run (no identity yet) Join puts the address into the server step instead, where Connect is the
//! person's next tap, so the first run's own order (server, then identity) is kept.

use egui::RichText;

use humanity_core::i18n::{t, tf};

use super::Link;
use crate::gui::theme::Theme;
use crate::gui::widgets::window_fit::Fitted as _; // every window fits a phone (widgets/window_fit.rs)
use crate::gui::widgets::{self, with_hint};
use crate::gui::{GuiPage, GuiState};

/// A join link waiting for the person's answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ask {
    /// The server's address, checked by the router (`Shape::Server`).
    pub server: String,
    /// The name to show: the link's, else the address's host.
    pub name: String,
    /// The name came from the link (so the dialog says the address is what counts).
    pub named_by_link: bool,
}

/// What the person answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Join,
    NotNow,
}

/// The host part of an address, for a name when the link gives none.
pub fn host_of(server: &str) -> String {
    let rest = server.split_once("://").map(|(_, r)| r).unwrap_or(server);
    rest.split(['/', '?']).next().unwrap_or(rest).to_string()
}

/// Put a routed join link's question up (replacing any earlier one). Asks only.
pub fn ask(state: &mut GuiState, link: &Link) {
    let Some(server) = link.get("server") else { return };
    let given = link.get("name").map(str::to_string);
    state.tools.links.join_ask = Some(Ask {
        server: server.to_string(),
        name: given.clone().unwrap_or_else(|| host_of(server)),
        named_by_link: given.is_some(),
    });
}

/// The person answered the question up now (the module docs). Nothing when none is up.
pub fn answer(state: &mut GuiState, answer: Answer) {
    let Some(ask) = state.tools.links.join_ask.take() else { return };
    if answer == Answer::NotNow {
        log::info!("links: a join link was turned down");
        // An add link that waited for this server's join goes with it (src/links/add.rs).
        if state.tools.links.add.as_ref().is_some_and(|p| super::add::origin_of(&p.server) == super::add::origin_of(&ask.server)) {
            state.tools.links.add = None;
        }
        return;
    }
    if !state.shell.onboarding_complete {
        // The first run: the server step with this address in it; its Connect is the next tap.
        state.servers.server_url = ask.server.clone();
        state.servers.server_connected = false;
        state.servers.server_check_error.clear();
        state.servers.server_check_rx = None;
        state.hold_dialling_until_connect();
        // The language step stays first (2026-12-08, mobile-pilot.md C10 (b)): a village's link
        // that opens the app for the first time must not skip it. The address waits in the server
        // step, which follows the welcome.
        if state.shell.onboarding_step != crate::gui::pages::title::language::STEP {
            state.shell.onboarding_step = 1;
        }
        log::info!("links: a join link filled the first run's server step");
        return;
    }
    let norm = crate::gui::pages::chat::norm_server_url;
    let url = norm(&ask.server);
    if !state.chat.chat_servers.iter().any(|s| norm(&s.url) == url) {
        state.chat.chat_servers.push(crate::gui::ChatServer {
            id: format!("srv_{url}"),
            name: ask.name.clone(),
            url: url.clone(),
            connected: false,
            channels: Vec::new(),
            voice_channels: Vec::new(),
        });
        state.prefs.settings_dirty = true;
    }
    if norm(&state.servers.server_url) != url || state.chat.ws_client.is_none() {
        log::info!("links: joining the server a link named, at the person's yes");
        state.switch_to_server(&url, &ask.name);
    }
    if state.shell.active_page != GuiPage::Chat {
        state.go(GuiPage::Chat, crate::gui::How::Beside);
    }
}

/// Draw the question when one is up, and the words about a refused link once (engine/
/// frame_ui_run.rs, every frame). While the passphrase is being asked for, the question waits.
pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    if let Some(key) = state.tools.links.refused.take() {
        let now = ctx.input(|i| i.time);
        state.toast(humanity_core::i18n::t_dyn(key), crate::gui::ToastKind::Error, now);
    }
    if state.identity.passphrase_needed {
        return;
    }
    let Some(ask) = state.tools.links.join_ask.clone() else { return };
    let mut answered = None;
    // A popup of its own rather than `widgets::dialog`, whose close cross is 14 points, too small
    // for a finger (the phone path sweep's join_link_ask scene). Back and Escape are Not now; a
    // stray tap beside it is not, so a person new to phones does not lose the question by accident.
    let id = egui::Id::unique("join_link_ask");
    let shade = crate::gui::layers::shade(ctx, id, crate::gui::layers::Close::Keys, Theme::c32(&theme.bg_modal));
    if shade.wants_close() {
        answered = Some(Answer::NotNow);
    }
    let width = (ctx.content_rect().width() - 32.0).clamp(200.0, 460.0);
    let _ = crate::gui::layers::window(ctx, id, t("links.join_title"), crate::gui::layers::Layer::PopupWindow)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .default_width(width)
        .max_width(width)
        .show_fitted(ctx, |ui| {
        ui.label(RichText::new(tf("links.join_question", &[("name", &ask.name)])).size(theme.font_size_heading).color(theme.text_primary()).strong());
        ui.add_space(theme.spacing_xs);
        ui.label(RichText::new(tf("links.join_address", &[("address", &ask.server)])).size(theme.font_size_body).color(theme.accent()));
        if ask.named_by_link {
            ui.label(RichText::new(t("links.join_named_by_link")).size(theme.font_size_small).color(theme.text_muted()));
        }
        ui.add_space(theme.spacing_sm);
        ui.label(RichText::new(t("links.join_body")).size(theme.font_size_body).color(theme.text_secondary()));
        if !state.shell.onboarding_complete {
            ui.add_space(theme.spacing_xs);
            ui.label(RichText::new(t("links.join_first_run")).size(theme.font_size_small).color(theme.text_muted()));
        }
        ui.add_space(theme.spacing_md);
        ui.horizontal_wrapped(|ui| {
            if with_hint(ui, "links.join_yes_hint", |ui| widgets::primary_button(ui, theme, t("links.join_yes"))) {
                answered = Some(Answer::Join);
            }
            ui.add_space(theme.spacing_sm);
            if with_hint(ui, "links.join_no_hint", |ui| widgets::secondary_button(ui, theme, t("links.join_no"))) {
                answered = Some(Answer::NotNow);
            }
        });
        });
    if let Some(a) = answered {
        answer(state, a);
    }
}
