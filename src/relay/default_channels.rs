//! The channels every server makes for itself (2026-11-02, docs/design/chat-channels.md section 4):
//! #announcements, #local, #global and #feedback, read from `data/server/default_channels.json`.
//!
//! WHY A DATA FILE (CLAUDE.md, infinite-of-x): the set used to be written in three places, #general
//! in `Storage::ensure_default_channel`, #announcements in relay/mod.rs's first-boot seed (and again
//! in scripts/seed-announcements.js), #local in the guaranteed-local-room block beside it. Adding
//! #feedback would have been a fourth. Now a default channel is a row of one file, and the code
//! here is the one place that makes them.
//!
//! WHY COMPILED IN (`include_str!`): the relay is built on GitHub and the program alone is swapped
//! in on the VPS; a server that follows releases (public.guide, scripts/relay-follow-releases.sh)
//! does check the repo out at the release, but a server run from the program alone would have no
//! `data/` beside it. The set is part of what a release does, so it travels inside the program, the
//! way `data/admin/actions.json` does (relay/admin/mod.rs). A server's admin changes their channels
//! in Server Settings, not in this file.
//!
//! WHEN EACH IS MADE: at every start (relay/mod.rs `run_relay`). A channel marked `always` is made
//! whenever it is missing: #global, which every server has, and #local while the guaranteed local
//! room is on (Server Settings > Linked servers) and no local-only channel is left. One marked `once` is
//! made the first time a server starts with it in the set, then recorded (`server_state`
//! `default_channel_made:<id>`), so a channel an admin deleted stays deleted (BUG-036): that is how
//! the live servers get #feedback at their next start. A channel already there keeps whatever its
//! admin set; only one made here gets the file's levels, place, voice and federation.

use humanity_protocol::chat_access::{PostLevel, ReadLevel};
use serde::Deserialize;

use crate::relay::storage::Storage;

/// The file, as built into the program.
const DEFAULT_CHANNELS_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/server/default_channels.json"));

/// When a default channel is made.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Made {
    /// Whenever it is missing, at every start.
    Always,
    /// The first time this server starts with it in the set; a deleted one stays deleted.
    Once,
    /// Never by itself: when an admin makes a channel of that name ([`settle`]). #ama says who
    /// answers there, which is only true where that person reads it.
    Asked,
}

/// One row of `data/server/default_channels.json`.
#[derive(Debug, Clone, Deserialize)]
pub struct DefaultChannel {
    pub id: String,
    pub name: String,
    /// A word key in data/i18n/en.json, made into this server's words when the channel is made.
    pub description: String,
    pub read_level: String,
    pub post_level: String,
    pub position: i32,
    pub local_only: bool,
    pub federated: bool,
    pub voice: bool,
    /// The longest line anyone may post here, replacing each poster's role limit (GitHub #85,
    /// 2026-12-21); 0 or left out: the role's own. #feedback's is the Bugs page's 10,000, so a
    /// first-time visitor can send several paragraphs.
    #[serde(default)]
    pub max_chars: u32,
    /// How long it keeps its messages, in minutes (chat-channels.md section 9); 0: forever; left out:
    /// as the server. #announcements is kept forever: the front page and the Devlog read every
    /// release from it (front_door.rs).
    #[serde(default)]
    pub keep_minutes: Option<i64>,
    /// The word key of the text pinned at its top (chat-channels.md section 8); left out: none.
    #[serde(default)]
    pub pinned: Option<String>,
    /// The word key of the heading it stands under (chat-channels.md section 10); left out: none.
    #[serde(default)]
    pub heading: Option<String>,
    pub made: Made,
}

impl DefaultChannel {
    pub fn read(&self) -> ReadLevel {
        ReadLevel::from_stored(&self.read_level)
    }

    pub fn post(&self) -> PostLevel {
        PostLevel::from_stored(&self.post_level)
    }

    /// The channel's description in this server's words: the English of data/i18n/en.json as built
    /// into the program. A description is the server's own, stored as words when the channel is
    /// made (an admin edits it in Server Settings), and the server build has no word lookup of its
    /// own (humanity_core::i18n is the desktop's); a key en.json lacks reads as itself.
    pub fn words(&self) -> String {
        english(&self.description).to_string()
    }

    /// The text pinned at its top, in this server's words; empty when it has none. The apps show a
    /// text that is still these words in the reader's own language, with its glossary terms, which
    /// the server's plain words leave out (`pinned_key`).
    pub fn pinned_words(&self) -> String {
        self.pinned.as_deref().map_or_else(String::new, |key| humanity_core::words::plain(english(key)))
    }
}

/// The word key of the text pinned at the top of the default channel `id`, when `text` is still
/// the one it came with: the app then shows it in the reader's language instead of the server's
/// English. An admin's own words, and any other channel's, have no key.
pub fn pinned_key(id: &str, text: &str) -> Option<&'static str> {
    get(id).and_then(|c| c.pinned.as_deref()).filter(|key| !text.is_empty() && humanity_core::words::plain(english(key)) == text)
}

/// The word key of a heading that is still one this file gives (chat-channels.md section 10): the app
/// then shows it in the reader's language. An admin's own heading has none.
pub fn heading_key(heading: &str) -> Option<&'static str> {
    all().iter().filter_map(|c| c.heading.as_deref()).find(|key| english(key) == heading)
}

/// The English words kept under `key` in data/i18n/en.json as built into the program; a key the
/// file lacks reads as itself.
pub fn english(key: &str) -> &str {
    static ENGLISH: std::sync::OnceLock<serde_json::Value> = std::sync::OnceLock::new();
    let english = ENGLISH.get_or_init(|| serde_json::from_str(humanity_core::embedded_data::I18N_EN_JSON).unwrap_or(serde_json::Value::Null));
    key.split('.').fold(english, |v, part| &v[part]).as_str().unwrap_or(key)
}

#[derive(Deserialize)]
struct File {
    channels: Vec<DefaultChannel>,
}

/// The default channels, in the file's order. The file is part of the program, and its test
/// (`default_channels_tests.rs`) parses it, so a file that does not parse is a build that fails
/// its tests, never a server that starts without channels.
pub fn all() -> &'static [DefaultChannel] {
    static ALL: std::sync::OnceLock<Vec<DefaultChannel>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| {
        serde_json::from_str::<File>(DEFAULT_CHANNELS_JSON)
            .expect("data/server/default_channels.json is built into the relay and parses (its test checks)")
            .channels
    })
}

/// The default channel `id`, if it is one.
pub fn get(id: &str) -> Option<&'static DefaultChannel> {
    all().iter().find(|c| c.id == id)
}

/// The `server_state` key that records a `once` channel as made on this server.
fn made_key(id: &str) -> String {
    format!("default_channel_made:{id}")
}

/// Make the default channels this server is missing (module docs say which and when), and return
/// the ids made. `local_room_wanted` is Server Settings' guaranteed local room.
pub fn make_missing(db: &Storage, local_room_wanted: bool) -> Vec<String> {
    let mut made = Vec::new();
    for ch in all() {
        let wanted = if ch.local_only {
            // The guarantee: a local-only room exists while it is on, whatever it is called now.
            local_room_wanted && !db.any_local_only_channel().unwrap_or(true)
        } else {
            match ch.made {
                Made::Always => !db.channel_exists(&ch.id).unwrap_or(true),
                Made::Once => db.get_state(&made_key(&ch.id)).ok().flatten().is_none(),
                Made::Asked => false,
            }
        };
        if !wanted {
            continue;
        }
        if make(db, ch) {
            made.push(ch.id.clone());
        } else if ch.local_only && db.channel_exists(&ch.id).unwrap_or(false) {
            // The guarantee turned back on over a #local that became an ordinary channel while it
            // was off: that room is the local room again (as before 2026-11-02).
            let _ = db.set_channel_local_only(&ch.id, true);
            tracing::info!("Guaranteed local-only room: #{} is local only again", ch.id);
        }
        if ch.made == Made::Once {
            let _ = db.set_state(&made_key(&ch.id), "true");
        }
    }
    for ch in all() {
        keep_pinned_text(db, &ch.id, &ch.pinned_words());
    }
    made
}

/// The `server_state` key that records the pinned text this file last gave a channel.
fn pinned_state(id: &str) -> String {
    format!("default_pinned_text:{id}")
}

/// Give the default channel `id` the file's pinned text, `words`: a server that has the channel
/// already gets it too, and one that has an older one of ours gets the newer. A text an admin
/// wrote stays, and so does an empty one they emptied: what is there now is changed only when it
/// is what this function last wrote, or already the file's (then only the note of it is missing).
fn keep_pinned_text(db: &Storage, id: &str, words: &str) {
    if !db.channel_exists(id).unwrap_or(false) {
        return;
    }
    let ours = db.get_state(&pinned_state(id)).ok().flatten().unwrap_or_default();
    if ours == words {
        return;
    }
    let now = db.channel_pinned_text(id);
    if now == words || (now == ours && db.set_channel_pinned_text(id, words).unwrap_or(false)) {
        let _ = db.set_state(&pinned_state(id), words);
    }
}

/// Make one default channel with the file's settings. False when it was already there (then
/// nothing about it is changed).
fn make(db: &Storage, ch: &DefaultChannel) -> bool {
    if !db.create_channel(&ch.id, &ch.name, Some(&ch.words()), "system", ch.post()).unwrap_or(false) {
        return false;
    }
    settle(db, ch);
    tracing::info!("Default channel made: #{}", ch.id);
    true
}

/// An admin made the channel `id` by hand: a default one gets the file's settings, whatever way it
/// was made. (A local-only room is the guarantee's to make: by hand it is an ordinary channel.)
pub fn settle_if_default(db: &Storage, id: &str) {
    if let Some(ch) = get(id).filter(|c| !c.local_only) {
        settle(db, ch);
        if db.list_channels().unwrap_or_default().iter().any(|c| c.0 == id && c.2.as_deref().unwrap_or_default().is_empty()) {
            let _ = db.set_channel_description(id, &ch.words());
        }
    }
}

/// Give a channel just made the file's settings.
fn settle(db: &Storage, ch: &DefaultChannel) {
    let _ = db.set_channel_access(&ch.id, ch.read(), ch.post());
    let _ = db.set_channel_position(&ch.id, ch.position);
    let _ = db.set_channel_voice_enabled(&ch.id, ch.voice);
    let _ = db.set_channel_max_chars(&ch.id, ch.max_chars);
    // One made again (a #local deleted while the guarantee is on) has its text again too.
    let _ = db.set_channel_pinned_text(&ch.id, &ch.pinned_words());
    let _ = db.set_channel_heading(&ch.id, ch.heading.as_deref().map_or("", english));
    if ch.local_only {
        let _ = db.set_channel_local_only(&ch.id, true);
    } else {
        let _ = db.set_channel_federated(&ch.id, ch.federated);
    }
}

#[cfg(test)]
#[path = "default_channels_tests.rs"]
mod tests;
