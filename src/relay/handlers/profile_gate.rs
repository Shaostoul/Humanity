//! Who may keep and receive a profile, and the words a refused save says (2026-11-29, the critic's
//! review of the social links; moved out of handlers/profile.rs under the file-size ratchet).
//!
//! A profile is kept only under a name registered to the key saving it, and a person's own complete
//! copy (their privacy map, the fields and links they keep for friends) goes only to the keys the
//! name is registered to. A placeholder name ("Player", "Anonymous", "DesktopUser_1234",
//! live_conns.rs `is_placeholder_name`) is registered to nobody: its one profile row was shared by
//! everyone signed in under it, and connecting handed it over whole.

use std::sync::Arc;

use humanity_protocol::profile_copy::public_copy;
use crate::relay::handlers::profile::ask_for_copy;
use crate::relay::relay::{RelayMessage, RelayState};

/// The person's own complete copy sent on connect (`key` signed in as `name`), so their app can fill
/// its editor and save the whole profile back: their privacy map, the fields they keep for friends
/// and their links kept for friends included. None when the name is not registered to this key
/// (2026-11-29, the critic's review: a placeholder name such as "Player" or "DesktopUser_1234" is
/// registered to nobody, and its one profile row went, private fields and all, to whoever signed in
/// under it; all 10,000 DesktopUser names could be walked one connect each), or there is no profile.
/// Moved here from relay.rs's connect so the rule is tested.
pub fn own_copy_on_connect(state: &Arc<RelayState>, name: &str, key: &str) -> Option<RelayMessage> {
    if !state.db.keys_for_name(name).map(|keys| keys.iter().any(|k| k == key)).unwrap_or(false) {
        return None;
    }
    let (bio, socials, avatar_url, banner_url, pronouns, location, website, privacy) = state.db.get_profile_extended(name).ok().flatten()?;
    let opt = |s: String| if s.is_empty() { None } else { Some(s) };
    let privacy = if privacy.is_empty() { "{}".to_string() } else { privacy };
    // Whether this device should sign its profile's copy for other servers (BUG-191): on connect
    // only to narrow what is out there (`just_saved` false).
    let copy = public_copy(name, &bio, &avatar_url, &banner_url, &socials, &pronouns, &location, &website, &privacy);
    let ask = ask_for_copy(state, key, &copy, &privacy, false);
    Some(RelayMessage::ProfileData {
        name: name.to_string(),
        bio,
        socials,
        avatar_url: opt(avatar_url),
        banner_url: opt(banner_url),
        pronouns: opt(pronouns),
        location: opt(location),
        website: opt(website),
        accepts_files: Some(state.db.accepts_files_of(name)),
        privacy: Some(privacy),
        stored: Some(true),
        signed_at: Some(ask.signed_at),
        sign_now: Some(ask.sign_now),
        socials_for_friends: Some(state.db.socials_for_friends_of(name).unwrap_or_else(|_| "{}".to_string())),
        target: None, // sent straight to the socket that signed in
    })
}

/// Why a profile save under `name` from `key` is refused, in words, or None: the name must be
/// registered to the key (2026-11-29, the critic's review). A placeholder name nobody owns says so
/// and what to do; any other name not registered to this key says that.
pub fn save_refusal_for_name(state: &Arc<RelayState>, name: &str, key: &str) -> Option<String> {
    if state.db.keys_for_name(name).map(|keys| keys.iter().any(|k| k == key)).unwrap_or(false) {
        return None;
    }
    Some(if crate::relay::handlers::live_conns::is_placeholder_name(name) {
        format!(
            "Your profile was not saved: \"{name}\" is a placeholder name that nobody owns, so anyone signed in under it could read and change a profile kept under it. Choose a name of your own first (in the app: Settings > Account), then save your profile again."
        )
    } else {
        format!("Your profile was not saved: the name \"{name}\" is not registered to your key on this server.")
    })
}

/// `/link` from `key`, signed in as `display`: the words of its private answer, a one-time code for
/// linking another device into the name, or why there is none (2026-11-29, the second critic's
/// review: a code was made for whatever name the socket showed, so a socket signed in as "Player"
/// linked a device into it, and the device received the profile row everyone using "Player"
/// shared). Only a name registered to this key, never a placeholder (storage `create_link_code`).
/// Moved here from relay.rs's slash commands so the rule is tested.
pub fn link_command(state: &RelayState, key: &str, display: &str) -> String {
    match state.db.create_link_code(display, key) {
        Ok(Some(code)) => format!("🔗 Link code: {code} (enter it on your other device within 5 minutes; it works once)."),
        Ok(None) if crate::relay::handlers::live_conns::is_placeholder_name(display) => format!(
            "No link code: \"{display}\" is a placeholder name that nobody owns, so no device can be linked into it. Choose a name of your own first (in the app: Settings > Account)."
        ),
        Ok(None) => format!("No link code: the name \"{display}\" is not registered to your key on this server."),
        Err(e) => {
            tracing::error!("Failed to create link code: {e}");
            "No link code: the server could not make one; its log says why.".to_string()
        }
    }
}

/// Close every live socket of `keys` (2026-11-29, the second critic's review): a revoked device, or
/// the holders of a released name, stay connected otherwise, and a socket still showing a name it no
/// longer holds could link a device back into it. The way a kick closes them: each connection's tasks
/// see the key in `kicked_keys` and end, and the peer goes from the list so nothing more reaches it.
/// Only keys with a socket open now: a key put in `kicked_keys` with none open would have its next
/// connection closed instead (the set is cleared when a connection ends).
pub async fn close_sockets_of(state: &RelayState, keys: &[String]) {
    let open: Vec<String> = {
        let mut peers = state.peers.write().await;
        keys.iter().filter(|k| peers.remove(k.as_str()).is_some()).cloned().collect()
    };
    if !open.is_empty() {
        state.kicked_keys.write().await.extend(open);
    }
}

/// The keys of the sockets open now under `name` (a released name's holders).
pub async fn keys_signed_in_as(state: &RelayState, name: &str) -> Vec<String> {
    state.peers.read().await.values()
        .filter(|p| p.display_name.as_deref().is_some_and(|n| n.eq_ignore_ascii_case(name)))
        .map(|p| p.public_key_hex.clone())
        .collect()
}

/// A link refusal (`profile_links::refusal`'s code) in words for the notice a refused save sends.
/// The apps check the same rule before they save and say it in their own words beside the box, so
/// this is for an app or a page that did not.
pub fn link_refusal_words(code: &str) -> &'static str {
    match code {
        "links_too_long" => "the links together are longer than a server keeps",
        "links_too_many" => "more links than a server keeps",
        "link_too_long" => "a link is longer than 256 characters",
        "link_spaces" => "a link holds a space, a line break or a character no link has",
        "link_not_https" => "a link does not start with https://",
        "link_not_ascii" => "a link holds a letter outside plain ASCII; the add box turns such an address into its plain form",
        "link_in_both" => "one link is in your public links and in your links kept for friends at once",
        "live_without_stream" => "\"I'm live\" was sent without a link marked as a stream",
        _ => "they are not in the shape both apps write",
    }
}
