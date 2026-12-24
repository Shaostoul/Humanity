//! The member list: everyone registered on this server, sent whole once to each socket that signs
//! in, and from then on only what changed (2026-12-23, docs/design/flood-defense.md section 14).
//!
//! WHY. Every sign-in and every sign-out used to send the WHOLE list to EVERY socket. A row is
//! about 4 KB (a Dilithium3 key is 3,904 characters), so one person arriving among 100 cost the
//! server 40 MB, and among 400 about 650 MB: the load test's first thing to give way, long before
//! the shared world did.
//!
//! WHAT IS SENT NOW. `full_user_list` to the socket that signed in, and some seconds later to one the
//! relay skipped messages for (`resync`: what it missed may have been a change; [`again_at`]). To everybody, `member_changes`:
//! the rows that are new or differ from what was last told (`changed`, whole rows) and the names
//! that are gone (`gone`, lowercase). A member's row is found by its NAME, as the list has one row
//! a name. Sign-ins and sign-outs are gathered for a second ([`came_or_went`]), so a crowd arriving is one
//! message a second and not one a person; a change someone made on purpose (a role, a name, "I'm
//! live") goes at once ([`tell_changes`]). Whoever came or went has their row sent even when it is
//! as it was: an app drops a person's row on `peer_left`, and someone who closed one of their two
//! devices, or was back within the second, is still a member and perhaps still online.
//!
//! Presence privacy (2026-08-23): someone who hides their presence stays LISTED, so friends can
//! find them and fetch their key card, but shows as offline with no status, in the whole list and
//! in every change: one builder ([`rows`]) makes both.

use std::collections::{BTreeMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use crate::relay::relay::{RelayMessage, RelayState, UserInfo};

/// How long sign-ins and sign-outs are gathered before everyone is told: a second (a tenth in the
/// tests, which wait for it).
pub const GATHER_FOR: Duration = Duration::from_millis(if cfg!(test) { 100 } else { 1000 });

/// When the socket of the person `id` that skipped messages just now is sent the whole list again,
/// since one of them may have been a change to it: in ten to twenty seconds, whoever they are.
///
/// NOT AT ONCE (2026-12-23). What makes one socket skip usually makes them all, and the list is 1.6 MB
/// with 400 members: sent to everyone in the same moment it made them skip again, and again. The load
/// test's 400 people were sent 58 GB of lists in 65 seconds, and none of them saw anyone move.
pub fn again_at(id: &crate::relay::flood::KeyId) -> std::time::Instant {
    let spread = Duration::from_millis(10_000 + 10_000 * u64::from(id[0]) / 256);
    std::time::Instant::now() + if cfg!(test) { spread / 5 } else { spread }
}

/// What everyone here was last told about each member.
#[derive(Default)]
pub struct MemberList {
    /// Each row as last told, by the member's name in lowercase; None until someone first signs in,
    /// when there is nobody to tell yet. The whole rows (about 4 KB each, 2 MB for 500 members),
    /// because a socket that signs in is sent THIS list and not the one in the database that
    /// second: a member who left and came back between two tellings has not changed, so nobody is
    /// told, and a list read in between would show them offline on that one socket for good.
    /// reuse: not a reuse. It is the record of what was SENT, which only sending changes.
    told: tokio::sync::Mutex<Option<Rows>>,
    /// Who came or went since the last telling, by name in lowercase ([`came_or_went`]).
    moved: std::sync::Mutex<HashSet<String>>,
    /// A telling is on its way ([`came_or_went`]).
    waiting: AtomicBool,
}

/// Members' rows by name in lowercase, so in the order of their names.
type Rows = BTreeMap<String, UserInfo>;

/// Every member's row as it stands now, as anyone here may see it. None when the database could not
/// be read: nobody is then told that every member is gone.
async fn rows(state: &RelayState) -> Option<Rows> {
    let all = state.db.list_all_users_with_keys().map_err(|e| tracing::error!("member list: {e}")).ok()?;
    let online: HashSet<String> = state.peers.read().await.values().filter_map(|p| p.display_name.as_ref().map(|n| n.to_lowercase())).collect();
    let hidden = state.db.hidden_presence_keys();
    let cards = state.db.key_card_times();
    let lives = state.db.live_times().unwrap_or_default(); // the "live" badges (2026-11-29)
    let statuses = state.user_statuses.read().await;
    let row = |(name, public_key, role, key_count): (String, String, String, usize)| {
        let lower = name.to_lowercase();
        let masked = hidden.contains(&public_key);
        // A bot (a bot_ key) is always shown as online.
        let online = !masked && (public_key.starts_with("bot_") || online.contains(&lower));
        let (status, status_text) = if masked {
            ("offline".to_string(), String::new())
        } else {
            statuses.get(&lower).cloned().unwrap_or_else(|| ("online".to_string(), String::new()))
        };
        let key_card_at = cards.get(&public_key).copied();
        let live = lives.get(&lower).copied();
        (lower, UserInfo { name, public_key, role, online, key_count, status, status_text, key_card_at, live })
    };
    Some(all.into_iter().map(row).collect())
}

/// The whole list as everyone was last told it, for one socket. Whatever has changed since then
/// reaches that socket with the next telling, like everyone's.
pub async fn whole(state: &RelayState) -> RelayMessage {
    let mut told = state.member_list.told.lock().await;
    if told.is_none() {
        *told = rows(state).await;
    }
    RelayMessage::FullUserList { users: told.iter().flat_map(|rows| rows.values().cloned()).collect() }
}

/// Tell everyone what changed in the list since they were last told; nothing when nothing did, and
/// nothing before anyone was sent the list. The lock is held from reading the list to sending, so
/// two tellings at once go out in order.
pub async fn tell_changes(state: &RelayState) {
    let mut told = state.member_list.told.lock().await;
    let Some(before) = told.as_mut() else { return };
    // Before the list is read: whoever moves while it is being read is told of again next time.
    let moved = std::mem::take(&mut *state.member_list.moved.lock().unwrap_or_else(|e| e.into_inner()));
    let Some(now) = rows(state).await else { return };
    let tell = |(name, row): &(&String, &UserInfo)| moved.contains(*name) || before.get(*name) != Some(*row);
    let changed: Vec<UserInfo> = now.iter().filter(tell).map(|(_, row)| row.clone()).collect();
    let gone: Vec<String> = before.keys().filter(|name| !now.contains_key(*name)).cloned().collect();
    if !changed.is_empty() || !gone.is_empty() {
        let _ = state.broadcast_tx.send(RelayMessage::MemberChanges { changed, gone });
        *before = now;
    }
}

/// `name` signed in or out with `key`: everyone is told within [`GATHER_FOR`], with whoever else
/// did. Someone who hides their presence is not marked as having moved: their row says the same
/// before and after, and sending it again would tell everyone that they had just come or gone.
pub fn came_or_went(state: &Arc<RelayState>, key: &str, name: &str) {
    if !state.db.presence_hidden(key) {
        state.member_list.moved.lock().unwrap_or_else(|e| e.into_inner()).insert(name.to_lowercase());
    }
    if state.member_list.waiting.swap(true, Ordering::SeqCst) {
        return;
    }
    let state = state.clone();
    tokio::spawn(async move {
        tokio::time::sleep(GATHER_FOR).await;
        // Before the list is read: whoever comes while it is being told starts the next one.
        state.member_list.waiting.store(false, Ordering::SeqCst);
        tell_changes(&state).await;
    });
}

#[cfg(test)]
#[path = "member_list_tests.rs"]
mod tests;
