//! An organisation's chat and news, the engine's half (organisations rung 3g, 2026-12-14,
//! docs/design/organisations.md sections 8c.1 and 8c.4). The lines themselves are taken by the
//! arrival rule (engine/org_mail.rs `take`, through the store, gui/orgs_store_chat.rs); this raises
//! the notices they and the log's news call for:
//!
//! - `org_line`: a line from someone else in an organisation's chat (scope person, conversation
//!   `org:<id>`: muting that conversation stops it, and the writer's own notification level on their
//!   profile card applies, as for a direct message).
//! - `org_news`: an announcement posted or edited, or an event added, changed or called off, by
//!   someone else (same scope and conversation).
//!
//! Only live arrivals ring: a candidate waits in `OrgsPage::heard` until the live mailbox path that
//! carried the note takes it (engine/mailbox.rs `on_new`, engine/bg_connections.rs `bg_dm_new`); a
//! mailbox page drops them (what it brings shows as unread instead). Nothing from someone I blocked
//! rings (their lines are hidden too; their changes still count).

use humanity_protocol::org::{Act, OrgState};
use humanity_protocol::org_chat::Kept;

use crate::gui::GuiState;
use crate::notifications::Candidate;

/// At most this many notices wait for the live path (a note brings one; more are a page's).
const HEARD_MAX: usize = 8;

fn candidate(gs: &GuiState, kind: &str, org_id: &str, st: &OrgState, from_hex: &str, text: &str) -> Candidate {
    let me = hex::decode(&gs.profile.profile_public_key).unwrap_or_default();
    let from_did = humanity_protocol::did::did_for_pubkey(&hex::decode(from_hex).unwrap_or_default());
    Candidate {
        kind: kind.into(),
        from_me: from_hex == gs.profile.profile_public_key,
        from_level: crate::notifications::person_level(gs, from_hex),
        server: crate::gui::pages::chat::norm_server_url(&gs.servers.server_url),
        room: None,
        conversation: format!("org:{org_id}"),
        sender: crate::gui::pages::orgs::shown_word(&humanity_protocol::org_chat::writer(st, &me, &from_did)),
        room_name: st.name.clone(),
        text: crate::gui::pages::chat::reply::preview_of(text),
        ..Default::default()
    }
}

fn push(gs: &mut GuiState, c: Candidate) {
    let heard = &mut gs.chat.orgs_page.heard;
    if heard.len() >= HEARD_MAX {
        heard.remove(0);
    }
    heard.push(c);
}

/// Lines newly kept from `from_hex` in `org_id`'s chat: one notice for the newest, unless they are
/// mine or the writer is blocked (named by the page's fold, made when the lines were taken).
pub(crate) fn heard_lines(gs: &mut GuiState, org_id: &str, from_hex: &str, new: &[Kept]) {
    let Some(last) = new.iter().max_by_key(|k| k.line.ts) else { return };
    if from_hex == gs.profile.profile_public_key || crate::engine::block::is_blocked(gs, from_hex) {
        return;
    }
    let Some(st) = gs.chat.orgs_page.folded(org_id) else { return };
    let c = candidate(gs, "org_line", org_id, st, from_hex, &last.line.text);
    push(gs, c);
}

/// The log of `org_id` moved from `before` to `after` with a note from `from_hex`: one notice when an
/// announcement or an event changed by someone else's entry (its words, or the event's title).
pub(crate) fn heard_news(gs: &mut GuiState, org_id: &str, before: &OrgState, after: &OrgState) {
    let me = hex::decode(&gs.profile.profile_public_key).unwrap_or_default();
    let new_lines = after.log.iter().filter(|l| l.refused.is_none() && l.actor != me && !before.log.iter().any(|b| b.entry_id == l.entry_id));
    let mut news: Option<(String, String)> = None;
    for l in new_lines {
        let text = match &l.act {
            Some(Act::Announce { text, withdrawn: false, .. }) => text.clone(),
            Some(Act::Event { event }) => event.title.clone(),
            _ => continue,
        };
        news = Some((hex::encode(&l.actor), text));
    }
    let Some((from_hex, text)) = news else { return };
    if crate::engine::block::is_blocked(gs, &from_hex) {
        return;
    }
    let c = candidate(gs, "org_news", org_id, after, &from_hex, &text);
    push(gs, c);
}

/// The notice a live mailbox delivery raised in organisations' notes, if any (the newest), and the
/// rest dropped: one note, one notice.
pub(crate) fn take_heard(gs: &mut GuiState) -> Option<Candidate> {
    let out = gs.chat.orgs_page.heard.pop();
    gs.chat.orgs_page.heard.clear();
    out
}

/// A mailbox page was read: what it brought shows as unread, and rings nothing.
pub(crate) fn drop_heard(gs: &mut GuiState) {
    gs.chat.orgs_page.heard.clear();
}
