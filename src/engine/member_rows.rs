//! The member list's rows across a `full_user_list` (BUG-454, 2026-12-01).
//!
//! WHY. The server's full list has one row per NAME, under that name's first key
//! (relay/handlers/broadcast.rs `broadcast_full_user_list`). A person with more than one device has
//! more than one key: the others reach the app only in `peer_list` and `peer_joined`, while that
//! device is online. The app rebuilt its rows from each full list, which the server sends whenever
//! anyone connects or leaves, so the next one dropped the other devices' rows, and every name looked
//! up for those keys (a direct message, a contact request, the people list) showed the start of the
//! key instead. Seen by the operator on 2026-12-01: right after a contact request from his phone to
//! his website account, "shaostoul" showed as a key on the phone.
//!
//! WHAT. A row the new full list does not hold, learned while its device was online, is kept with
//! its name when the list holds that name under another key (a member the list no longer names is
//! not kept). `peer_left` and `member_left` still remove it (engine/frame_ws_poll.rs), so it lasts
//! only while that device is online, as before a full list came.

use crate::gui::ChatUser;

/// The rows of `old` to keep across a full list of `listed` (key, name) rows: an online row whose
/// key it does not list but whose NAME it lists under another key, which is that name's other
/// device. A member the list no longer names at all (erased, removed) is not kept.
pub(crate) fn kept_across_full_list(old: Vec<ChatUser>, listed: &[(&str, &str)]) -> Vec<ChatUser> {
    let mut kept: Vec<ChatUser> = Vec::new();
    for u in old {
        let key_listed = listed.iter().any(|(k, _)| *k == u.public_key);
        let name_listed = listed.iter().any(|(_, n)| humanity_protocol::names::same(n, &u.name));
        // `peer_list` appends on every sign-in, so a key can sit here twice: kept once.
        if !key_listed && name_listed && u.status != "offline" && !kept.iter().any(|k| k.public_key == u.public_key) {
            kept.push(u);
        }
    }
    kept
}

#[cfg(test)]
mod tests {
    use crate::gui::GuiState;
    use serde_json::json;

    fn on_frame(gs: &mut GuiState, frame: serde_json::Value) {
        let mut world = hecs::World::new();
        let mut out = Vec::new();
        crate::engine::frame_ws_poll::on_frame(gs, &mut world, &|_| true, &frame, "", 0.0, &mut out);
    }

    /// BUG-454. Seen red before the fix: after the full list, the website key's name was "kweb_key"
    /// (the start of its key), "a second device's name survives the full list" failed.
    #[test]
    fn a_second_devices_name_survives_the_full_list() {
        crate::config::keep_saves_off_disk();
        let mut gs = GuiState::default();
        gs.servers.server_url = "ws://127.0.0.1:9/ws".into();
        // Online: the name's first key (the desktop) and its website key.
        on_frame(&mut gs, json!({"type": "peer_joined", "public_key": "kweb_key_0001", "display_name": "shaostoul"}));
        assert_eq!(crate::engine::dm::dm_display_name(&gs, "kweb_key_0001"), "shaostoul");
        // Anyone connecting sends the full list: one row per name, under its first key.
        on_frame(&mut gs, json!({"type": "full_user_list", "users": [
            {"name": "shaostoul", "public_key": "kdesk_key_0001", "online": true, "key_count": 2},
            {"name": "phone_person", "public_key": "kphone_key_01", "online": true, "key_count": 1},
        ]}));
        assert_eq!(crate::engine::dm::dm_display_name(&gs, "kweb_key_0001"), "shaostoul", "a second device's name survives the full list");
        assert_eq!(crate::engine::reach::member_name(&gs, "kweb_key_0001"), ("shaostoul".to_string(), true), "and a contact request's row names it");
        assert_eq!(gs.chat.chat_users.iter().filter(|u| u.public_key == "kdesk_key_0001").count(), 1, "the listed rows are the list's, once");
        // The device leaves: its row goes, as before.
        on_frame(&mut gs, json!({"type": "peer_left", "public_key": "kweb_key_0001"}));
        assert!(!gs.chat.chat_users.iter().any(|u| u.public_key == "kweb_key_0001"), "gone once that device leaves");
        // A row the list holds is never kept twice, and a member it no longer names is not kept.
        on_frame(&mut gs, json!({"type": "full_user_list", "users": [
            {"name": "shaostoul", "public_key": "kdesk_key_0001", "online": true, "key_count": 2},
        ]}));
        assert_eq!(gs.chat.chat_users.len(), 1);
    }
}
