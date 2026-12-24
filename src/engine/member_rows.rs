//! The member list's rows: the whole list at sign-in (`full_user_list`), then what changes in it
//! (`member_changes`, 2026-12-23, relay/handlers/member_list.rs). The server we are on and the
//! servers in the background (engine/bg_connections.rs) keep them the same way.
//!
//! A PERSON'S OTHER DEVICES (BUG-454, 2026-12-01). The server's list has one row per NAME, under
//! that name's first key. A person with more than one device has more than one key: the others reach
//! the app only in `peer_list` and `peer_joined`, while that device is online. The app rebuilt its
//! rows from each full list, so the next one dropped the other devices' rows, and every name looked
//! up for those keys (a direct message, a contact request, the people list) showed the start of the
//! key instead. Seen by the operator on 2026-12-01: right after a contact request from his phone to
//! his website account, "shaostoul" showed as a key on the phone.
//!
//! So a row the server does not list, learned while its device was online, is kept with its name
//! while the server lists that NAME under another key. `peer_left` and `member_left` remove it
//! (engine/frame_ws_poll.rs), so it lasts only while that device is online.

use std::collections::HashSet;

use humanity_protocol::names::folded;
use serde_json::Value;

use crate::engine::bg_connections::parse_users;
use crate::gui::{ChatUser, GuiState};

/// `listed` is everyone: a member it no longer names (erased, removed) is not kept.
pub(crate) fn all(rows: &mut Vec<ChatUser>, listed: Vec<ChatUser>) {
    let named: HashSet<String> = listed.iter().map(|u| folded(&u.name)).collect();
    rows.retain(|u| named.contains(&folded(&u.name)));
    put(rows, listed, &[]);
}

/// Each of `changed` takes the place of that person's row, whose key and even whose name may be
/// new; everyone of a name in `gone` goes; the rest stay, a person's other devices among them.
pub(crate) fn put(rows: &mut Vec<ChatUser>, changed: Vec<ChatUser>, gone: &[String]) {
    let keys: HashSet<&str> = changed.iter().map(|u| u.public_key.as_str()).collect();
    let names: HashSet<String> = changed.iter().map(|u| folded(&u.name)).collect();
    let gone: HashSet<String> = gone.iter().map(|n| folded(n)).collect();
    // `peer_list` appends on every sign-in, so a key can sit here twice: kept once.
    let mut seen: HashSet<String> = HashSet::new();
    rows.retain(|u| {
        let name = folded(&u.name);
        let replaced = keys.contains(u.public_key.as_str()) || (names.contains(&name) && u.status == "offline");
        !replaced && !gone.contains(&name) && seen.insert(u.public_key.clone())
    });
    rows.extend(changed);
}

/// The names a `member_changes` says are gone.
pub(crate) fn gone(val: &Value) -> Vec<String> {
    val["gone"].as_array().into_iter().flatten().filter_map(|n| Some(n.as_str()?.to_string())).collect()
}

/// `full_user_list` from the server we are on.
pub(crate) fn on_full_list(gs: &mut GuiState, val: &Value) {
    let listed = parse_users(val.get("users"), "name", Some("online"), gs);
    log::info!("full_user_list received: {} users", listed.len());
    all(&mut gs.chat.chat_users, listed);
    gs.chat.chat_live.clear();
    note_live(gs, val.get("users"));
    after(gs);
}

/// `member_changes` from the server we are on.
pub(crate) fn on_changes(gs: &mut GuiState, val: &Value) {
    let changed = parse_users(val.get("changed"), "name", Some("online"), gs);
    put(&mut gs.chat.chat_users, changed, &gone(val));
    note_live(gs, val.get("changed"));
    after(gs);
}

/// Each of these members' public "I'm live" time (2026-11-29, the relay's `UserInfo::live`), or
/// that they have none now: the member list's live badge (pages/profile_links.rs `live_now`).
fn note_live(gs: &mut GuiState, users: Option<&Value>) {
    for u in users.and_then(|v| v.as_array()).into_iter().flatten() {
        let Some(key) = u["public_key"].as_str() else { continue };
        match u["live"].as_u64() {
            Some(at) => gs.chat.chat_live.insert(key.to_string(), at),
            None => gs.chat.chat_live.remove(key),
        };
    }
}

/// What waits on knowing who is here: the friends mirror (follows removal, 2026-08-24: the local
/// store holds the sets, `chat_users` supplies the rows), passes owed and withdrawals unconfirmed,
/// and a check that waited to know the owner.
fn after(gs: &mut GuiState) {
    crate::engine::dm::refresh_social_mirrors(gs);
    crate::engine::dm::sweep_friend_passes(gs);
    crate::engine::owner::on_users(gs);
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

    /// A CHANGE TOUCHES ONLY WHOM IT NAMES (2026-12-23): the server sends the whole list once, then
    /// what changes in it. Someone comes, renames themselves, goes live, is gone; everyone else, and
    /// a second device's row, stay as they were. A server in the background is kept the same way
    /// (`put` is both's).
    ///
    /// Seen red 2026-12-23 with `put` keeping the rows it replaces: "Bea once, online".
    #[test]
    fn a_change_to_the_member_list_touches_only_whom_it_names() {
        crate::config::keep_saves_off_disk();
        let mut gs = GuiState::default();
        gs.servers.server_url = "ws://127.0.0.1:9/ws".into();
        let rows = |gs: &GuiState| {
            let mut rows: Vec<String> = gs.chat.chat_users.iter().map(|u| format!("{} {} {}", u.name, u.public_key, u.status)).collect();
            rows.sort();
            rows
        };
        on_frame(&mut gs, json!({"type": "full_user_list", "users": [
            {"name": "Ann", "public_key": "k_ann", "online": true, "key_count": 2, "status": "busy"},
            {"name": "Bea", "public_key": "k_bea", "online": false, "key_count": 1},
        ]}));
        on_frame(&mut gs, json!({"type": "peer_joined", "public_key": "k_ann_phone", "display_name": "Ann"}));

        on_frame(&mut gs, json!({"type": "member_changes", "gone": [], "changed": [{"name": "Bea", "public_key": "k_bea", "online": true, "key_count": 1, "status": "online", "live": 1764400000000u64}]}));
        assert_eq!(rows(&gs), ["Ann k_ann busy", "Ann k_ann_phone online", "Bea k_bea online"], "Bea once, online; Ann and her phone as they were");
        assert_eq!(gs.chat.chat_live.get("k_bea"), Some(&1_764_400_000_000), "Bea is live");

        on_frame(&mut gs, json!({"type": "member_changes", "gone": ["bea"], "changed": [{"name": "Beatrix", "public_key": "k_bea", "online": true, "key_count": 1, "status": "online"}]}));
        assert_eq!(rows(&gs), ["Ann k_ann busy", "Ann k_ann_phone online", "Beatrix k_bea online"], "a new name is one person still");
        assert!(gs.chat.chat_live.is_empty(), "and live no more");

        // Ann's first device closes while her phone stays: the app drops that row, and the server
        // sends it again, as she is still online.
        on_frame(&mut gs, json!({"type": "peer_left", "public_key": "k_ann"}));
        on_frame(&mut gs, json!({"type": "member_changes", "gone": [], "changed": [{"name": "Ann", "public_key": "k_ann", "online": true, "key_count": 2, "status": "busy"}]}));
        assert_eq!(rows(&gs), ["Ann k_ann busy", "Ann k_ann_phone online", "Beatrix k_bea online"]);

        on_frame(&mut gs, json!({"type": "member_changes", "gone": ["ann"], "changed": []}));
        assert_eq!(rows(&gs), ["Beatrix k_bea online"], "a member who is gone goes with every device");
    }
}
