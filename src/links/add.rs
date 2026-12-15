//! A person's add link (chatpeople's My code, 2026-11-30: `https://<server>/add#<code>`,
//! src/gui/pages/chat/people/add_link.rs; docs/design/notifications.md section 13).
//!
//! The router reads it by data (data/links/kinds.json's `add` kind: its website form, the origin as
//! the server, the code after `#`, a base58 token) whether it comes as the website link or as
//! `humanityos://add?server=..&code=..`. Opening it: on the server the app is on, or on a saved one
//! (switched to first, as a channel link does), the Chat page opens and `add_link::open_code` finds
//! the person and opens their card, where Add sends a contact request only when tapped. On a server
//! not saved here, the join question comes first (src/links/join.rs: nothing connects without the
//! person's yes) and the add waits for it; Not now forgets both. It waits too until the app is
//! ready (the first run done, the identity unlocked), since a card needs a server and a key.

use super::Link;
use crate::gui::{GuiPage, GuiState};

/// A person's add link waiting to be opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pending {
    /// The server the person is on (the link's origin), checked by the router.
    pub server: String,
    /// Their code (base58 of their key's fingerprint), checked by the router.
    pub code: String,
}

/// Keep a routed add link until [`pump`] can open it (replacing any earlier one).
pub fn take(state: &mut GuiState, link: &Link) {
    let (Some(server), Some(code)) = (link.get("server"), link.get("code")) else { return };
    state.tools.links.add = Some(Pending { server: server.to_string(), code: code.to_string() });
}

/// `scheme://host[:port]` of an address, lower case: what a server is, for comparing links.
pub fn origin_of(url: &str) -> String {
    let url = url.trim().to_ascii_lowercase();
    match url.split_once("://") {
        Some((scheme, rest)) => format!("{scheme}://{}", rest.split(['/', '?', '#']).next().unwrap_or("")),
        None => url.split(['/', '?', '#']).next().unwrap_or("").to_string(),
    }
}

/// Every frame (`links::pump`): open the waiting add link once the app is ready and no join
/// question is up (the module docs).
pub fn pump(ctx: &egui::Context, state: &mut GuiState) {
    if !super::ready(state) || state.tools.links.join_ask.is_some() {
        return;
    }
    let Some(pending) = state.tools.links.add.take() else { return };
    let origin = origin_of(&pending.server);
    if origin_of(&state.active_server()) != origin {
        let saved = state.chat.chat_servers.iter().find(|s| origin_of(&s.url) == origin).map(|s| (s.url.clone(), s.name.clone()));
        match saved {
            Some((url, name)) => {
                state.switch_to_server(&url, &name);
            }
            None => {
                // Not joined here: the join question first; the add waits for the yes.
                state.tools.links.join_ask = Some(super::join::Ask { server: pending.server.clone(), name: super::join::host_of(&pending.server), named_by_link: false });
                state.tools.links.add = Some(pending);
                return;
            }
        }
    }
    if state.shell.active_page != GuiPage::Chat {
        state.go(GuiPage::Chat, crate::gui::How::From);
    }
    log::info!("links: an add link opens a person's card");
    crate::gui::pages::chat::people::add_link::open_code(ctx, state, &pending.code);
}
