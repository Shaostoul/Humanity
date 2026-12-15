//! Child of chat/composer.rs (#[path]): the words the composer's empty box shows, naming where a
//! line will go: the person of a direct message, a group, an organisation's chat, a Commons room and
//! the server that carries it, or a room. Moved out of composer.rs whole on 2026-12-14 (the
//! file-size ratchet: the organisation chat's composer line, rung 3g, took it over its budget).

use super::super::*;
use humanity_core::i18n::{t, tf};

/// The empty box's words for the open conversation.
pub(super) fn words(state: &mut GuiState) -> String {
    if let Some(words) = super::super::org_chat::composer_hint(state) {
        words // an organisation's conversation (chat/org_chat.rs)
    } else if state.chat.chat_active_channel.starts_with("dm:") {
        let pk = &state.chat.chat_active_channel["dm:".len()..];
        let name = state.chat.chat_dms.iter().find(|d| d.user_key == pk)
            .map(|d| d.user_name.as_str()).unwrap_or(t("chat.composer_hint.user"));
        tf("chat.composer_hint.dm", &[("name", &name)])
    } else if let Some(gid) = state.chat.chat_active_channel.strip_prefix("p2pgroup:") {
        let name = state.chat.p2p_groups.iter().find(|g| g.group_id == gid)
            .map(|g| g.name.as_str()).unwrap_or(t("chat.composer_hint.group"));
        tf("chat.composer_hint.group_encrypted", &[("name", &name)])
    } else if let Some(room) = commons_room_of(&state.chat.chat_active_channel) {
        // Name the outgoing server EXPLICITLY: in the first
        // field test a Commons send silently routed through a
        // background carrier while the operator sat on an
        // offline private server -- the composer must say
        // where the message will actually go. The send's own route
        // (chat/commons.rs), so the two cannot disagree.
        let via = match commons_route(state, room) {
            (true, _) => Some(server_display_name(&state.servers.server_url)),
            (false, Some(i)) => Some(server_display_name(&state.chat.connections[i].url)),
            (false, None) => None,
        };
        if commons_room_read_only(state, room) == Some(true) {
            tf("chat.composer_hint.read_only", &[("room", &room)])
        } else {
            match via {
                Some(v) => tf("chat.composer_hint.sends_via", &[("room", &room), ("server", &v)]),
                None => tf("chat.composer_hint.no_carrier", &[("room", &room)]),
            }
        }
    } else {
        tf("chat.composer_hint.room", &[("room", &state.chat.chat_active_channel)])
    }
}
