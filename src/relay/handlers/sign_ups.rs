//! Who becomes a new account here: the identify-time decisions about signing someone up.
//!
//!   - How many NEW accounts one address makes in an hour (v0.280.0 anti-spam; `puzzle_for_new`,
//!     `new_account`). Up to `new_accounts_per_hour` they come straight in, past it with the
//!     puzzle of flood.rs, and past `new_accounts_most_per_hour` not (both flood.rs
//!     `FloodSettings`, in Server Settings). Until 2026-12-24 the sixth in the hour was refused,
//!     so a class or a phone company's customers behind one address could not all join.
//!   - The member row of a key signing in (`join_as_member`), moved here from relay.rs on
//!     2026-10-04 for the same reasons; it refuses a key erased here, in the same step as it
//!     writes.
//!   - Accounts erased here, remembered for a limited time (BUG-135, the operator's decision
//!     of 2026-10-04; the table and its culling are storage/erased_accounts.rs). A key this
//!     relay remembers erasing is NOT signed up again by itself: its identify is answered with
//!     `account_erased` (`erased_here_frame`) and the socket is closed, never bound, so no
//!     name is registered, no member row, no presence, nothing (`tell_erased_and_close`). The
//!     log lines here name no key. The person comes back by pressing
//!     Connect (native, src/gui/pages/chat/left_panel.rs) or Enter (web, web/chat/app.js):
//!     only those send `sign_up_again` in the identify, and that forgets the entry
//!     (`erased_at_identify`). A game join from a key with an entry, on a socket bound before
//!     the erase, is refused with the existing `account_erased` reason (`refused_erased_join`,
//!     called by home_plots.rs `refused_join`). Bots (`bot_` keys) are never affected.

use crate::relay::flood::FloodSettings;
use crate::relay::relay::{RelayMessage, RelayState};
use std::sync::Arc;
use std::time::Instant;

/// The hour a new account counts for its address.
const NEW_ID_WINDOW_SECS: u64 = 3600;

/// What a connection past its address's most is told before it is closed.
pub const TOO_MANY_NEW_ACCOUNTS: &str = "Too many new accounts from this connection in the last hour. Try again later, or contact the relay operator if this looks wrong.";

/// The most addresses the new-identity table holds (2026-11-29, BUG-434). Its entries were never
/// dropped, so it grew by one entry for every address that ever made an account; and since the onion
/// door (relay/onion.rs) counts every Tor circuit as an address of its own, a circuit being cheap to
/// make, that would be a table anyone could grow. Full, it first drops the addresses with nothing in
/// the hour (at most once a second), then the LEAST RECENTLY ACTIVE address, one for each newcomer.
///
/// Why drop rather than share (the review of 2026-11-29): a full table whose newcomers shared one
/// overflow count let one attacker with 50,000 addresses (Tor circuits, or the /64s of one free
/// IPv6 /48) fill it within the hour and then refuse every newcomer on the relay, clearnet ones
/// included, one address's allowance among all of them. Dropping the oldest turns running out of room
/// into a weaker limit for whoever already holds that many addresses (each of theirs is forgotten
/// before it comes back), never into a lockout of anyone else: a newcomer always has a count of its
/// own. Drops are counted ([`NewIdentities::evicted`]), shown by the admin registry's
/// `flood.status` (`new_accounts`) and said in the log at most once a minute.
pub const NEW_ID_TABLE_CAP: usize = 50_000;

/// What a new account from an address takes now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NewAccount {
    /// It comes in, as does every key with an account here.
    In,
    /// It comes in with a puzzle of these bits answered.
    Puzzle(u8),
    /// Its address made as many as it may in an hour.
    TooMany,
}

/// What the next new account from an address takes that `made` so many in the hour: one bit more of
/// puzzle for each doubling past the free ones, as for sign-ins (flood.rs `at_identify`).
fn next(made: usize, s: &FloodSettings) -> NewAccount {
    let (free, most) = (s.new_accounts_per_hour as usize, s.new_accounts_most_per_hour as usize);
    if made >= most {
        NewAccount::TooMany
    } else if made < free {
        NewAccount::In
    } else {
        let doublings = ((made + 1) as f64 / free.max(1) as f64).log2().floor() as u8;
        NewAccount::Puzzle(s.puzzle_bits.saturating_add(doublings).min(s.puzzle_max_bits))
    }
}

/// "New" is a key with no `registered_names` row here. A bot has no account and answers no puzzle.
fn is_new(state: &RelayState, public_key: &str) -> bool {
    !public_key.starts_with("bot_") && !state.db.pubkey_is_registered(public_key).unwrap_or(false)
}

/// When a sign-in is claimed: the puzzle a new account from `client_ip` answers with its proof, None
/// when it needs none. Nothing is counted for a claim, which proves nothing: whoever shares an
/// address could use up its accounts with keys they do not hold. An address past its most is asked
/// for none either, so that nobody's device works for a refusal.
pub fn puzzle_for_new(state: &RelayState, client_ip: &str, public_key: &str) -> Option<u8> {
    if !is_new(state, public_key) {
        return None;
    }
    let settings = state.flood.settings();
    let table = state.new_identity_per_ip.lock().unwrap_or_else(|e| e.into_inner());
    match table.made(client_ip, &crate::relay::flood::key_id(public_key), Instant::now()).map(|made| next(made, &settings)) {
        Some(NewAccount::Puzzle(bits)) => Some(bits),
        _ => None,
    }
}

/// When the key is proven: whether it comes in, counted for its address when it does. `solved`: it
/// answered a puzzle with this proof. The count is read again here, because any number of sockets can
/// be asked for their proofs while it still stands at none.
pub fn new_account(state: &RelayState, client_ip: &str, public_key: &str, solved: bool) -> NewAccount {
    if !is_new(state, public_key) {
        return NewAccount::In;
    }
    let settings = state.flood.settings();
    // All map mutation under the lock; a plain value comes out, so the caller's .await never
    // holds the (std, not Send) guard.
    let comes = {
        let mut table = state.new_identity_per_ip.lock().unwrap_or_else(|e| e.into_inner());
        table.come(NEW_ID_TABLE_CAP, client_ip, public_key, solved, &settings, Instant::now())
    };
    if comes == NewAccount::TooMany {
        tracing::warn!("Too many new accounts in an hour from address {}", crate::relay::client_addr::tag_for_log(client_ip));
    }
    comes
}

/// The new keys each address made in the last hour (`RelayState::new_identity_per_ip`), at most
/// [`NEW_ID_TABLE_CAP`] addresses. A key is kept as the first 16 bytes of its BLAKE3 (flood.rs
/// `key_id`), never its text: a Dilithium3 key in hex is 3,904 characters, so 50,000 addresses with
/// five keys each held about 1 GB (the review of 2026-11-29); as digests, a few MB.
#[derive(Debug, Default)]
pub struct NewIdentities {
    by_address: std::collections::HashMap<String, Recent>,
    /// When the table last swept itself: at most once a second, so a flood of new addresses
    /// cannot make every sign-in scan the whole table for quiet entries.
    last_sweep: Option<Instant>,
    /// Addresses dropped to make room since the start (the admin view, the log).
    evicted: u64,
    /// When the log last said the table was full (at most once a minute).
    last_said: Option<Instant>,
}

fn within_the_hour(when: &Instant, now: Instant) -> bool {
    now.saturating_duration_since(*when).as_secs() < NEW_ID_WINDOW_SECS
}

/// One address's new keys in the hour, and when it was last asked about.
#[derive(Debug)]
struct Recent {
    keys: Vec<(crate::relay::flood::KeyId, Instant)>,
    last: Instant,
}

impl NewIdentities {
    /// How many new keys came from `client_ip` in the hour ending `now`; None when `id` is one of them.
    fn made(&self, client_ip: &str, id: &crate::relay::flood::KeyId, now: Instant) -> Option<usize> {
        let Some(recent) = self.by_address.get(client_ip) else { return Some(0) };
        let in_hour: Vec<_> = recent.keys.iter().filter(|(_, when)| within_the_hour(when, now)).collect();
        (!in_hour.iter().any(|(k, _)| k == id)).then_some(in_hour.len())
    }

    /// `public_key`, a new key, is proven from `client_ip`: what it takes to come in, and counted, in a
    /// table of at most `cap` addresses, when it does.
    fn come(&mut self, cap: usize, client_ip: &str, public_key: &str, solved: bool, s: &FloodSettings, now: Instant) -> NewAccount {
        let id = crate::relay::flood::key_id(public_key);
        if let Some(recent) = self.by_address.get_mut(client_ip) {
            recent.last = now;
        }
        let Some(made) = self.made(client_ip, &id, now) else { return NewAccount::In };
        match next(made, s) {
            NewAccount::In => {}
            NewAccount::Puzzle(_) if solved => {}
            not_yet => return not_yet,
        }
        self.make_room(cap, client_ip, now);
        let recent = self.by_address.entry(client_ip.to_string()).or_insert(Recent { keys: Vec::new(), last: now });
        recent.keys.retain(|(_, when)| within_the_hour(when, now));
        recent.keys.push((id, now));
        NewAccount::In
    }

    /// Room for `client_ip` in a table of at most `cap` addresses.
    fn make_room(&mut self, cap: usize, client_ip: &str, now: Instant) {
        if !self.by_address.contains_key(client_ip) && self.by_address.len() >= cap {
            if self.last_sweep.is_none_or(|at| now.saturating_duration_since(at).as_secs() >= 1) {
                self.last_sweep = Some(now);
                self.by_address.retain(|_, recent| recent.keys.iter().any(|(_, when)| within_the_hour(when, now)));
            }
            // Still full: the least recently active address makes room, one for each newcomer.
            while self.by_address.len() >= cap {
                let Some(oldest) = self.by_address.iter().min_by_key(|(_, recent)| recent.last).map(|(a, _)| a.clone()) else {
                    break;
                };
                self.by_address.remove(&oldest);
                self.evicted += 1;
                if self.last_said.is_none_or(|at| now.saturating_duration_since(at).as_secs() >= 60) {
                    self.last_said = Some(now);
                    tracing::warn!(
                        "The new-accounts-an-hour table is full ({cap} addresses, each active in the hour): the least recently active address was dropped to make room ({} so far). Someone may be making accounts from many addresses.",
                        self.evicted
                    );
                }
            }
        }
    }

    /// How many addresses the table holds now.
    pub fn tracked(&self) -> usize {
        self.by_address.len()
    }

    /// Addresses dropped to make room since the start.
    pub fn evicted(&self) -> u64 {
        self.evicted
    }
}

// Placed before the erase paths below on purpose: its "Auto-joined member" line names the
// key of a NEW member, which by then is not an erased account (the log test,
// `sign_up_logs_never_name_the_key`, reads from `erased_at_identify` on).

/// The member row for a key signing in (moved here verbatim from relay.rs's identify path on
/// 2026-10-04, apart from the refusal, to keep relay.rs inside its line budget): an existing
/// member's last-seen time and name are updated; a new one joins (open server model) and
/// everyone is told. Not for bots (`bot_` keys), anonymous viewers (`viewer_`), the sample
/// and test clients (scripts/ai-sample-client.js makes RANDOM hex keys, so only their names
/// tell; operator 2026-05-12: "I successfully kicked the bots on the first try. However, once
/// I rebooted they were back") or a placeholder name.
///
/// False when this relay remembers the key erasing its account here: the join checks that in
/// the same step as it writes (`join_server_unless_erased`), so an erase that landed after the
/// identify's own check still wins. Nothing is written, and relay.rs then tells and closes
/// (`tell_erased_and_close`) before it binds anything (review of BUG-135 option 2, second
/// round, finding 8: the refusal used to come after the bind, silent, leaving the erased key
/// signed in without a member row).
pub fn join_as_member(state: &RelayState, public_key: &str, final_name: &Option<String>) -> bool {
    let nm = final_name.as_deref().unwrap_or("");
    let is_test_bot_name = nm.starts_with("AISampleBot") || nm.starts_with("TestBot") || nm.starts_with("SampleBot");
    if public_key.starts_with("bot_")
        || public_key.starts_with("viewer_")
        || is_test_bot_name
        || crate::relay::handlers::live_conns::is_placeholder_name(nm)
    {
        if is_test_bot_name {
            tracing::info!("Test-bot connection accepted (name='{nm}') — not auto-joining server_members.");
        }
        return true;
    }
    let member_name = nm; // non-placeholder means non-empty: a real chosen name
    if state.db.is_member(public_key) {
        // Already a member — update last_seen, and the name when they have none.
        let _ = state.db.update_last_seen(public_key);
        let _ = state.db.name_member_without_one(public_key, member_name);
        return true;
    }
    match state.db.join_server_unless_erased(public_key, member_name) {
        Ok(true) => {
            tracing::info!("A new member joined the server");
            // A new member starts presence-hidden (`join_server_on`), and "X joined" sent to every
            // socket is the news that X is online right now (BUG-278, 2026-11-07). So it goes out
            // only for someone who shows their presence; the hidden newcomer still appears in the
            // full user list, masked offline.
            if !state.db.presence_hidden(public_key) {
                let _ = state.broadcast_tx.send(RelayMessage::MemberJoined {
                    public_key: public_key.to_string(),
                    name: final_name.clone(),
                    role: "member".to_string(),
                });
            }
            true
        }
        // Nothing written: erased here, or already a member (another socket joined first).
        Ok(false) => !state.db.erased_account_remembered(public_key),
        Err(e) => {
            tracing::error!("Failed to auto-join a member: {e}");
            true
        }
    }
}

/// The identify-time decision for a key whose possession was just proven (the Dilithium
/// challenge verified). True: this relay remembers the key erasing its account here, and the
/// identify did not ask to sign up again, so the caller answers with `tell_erased_and_close`
/// and binds nothing. False: proceed as usual. When the identify carries `sign_up_again` (only
/// the person's Connect or Enter sets it, never an automatic reconnect), the entry is
/// forgotten here and the key proceeds as a new sign-up. Runs only after the proof, so nobody
/// else can learn whether a key erased here, or forget someone else's entry.
///
/// The log lines name no key, not even its first characters (review finding 2): a 48-bit
/// prefix identifies a key against any list of known keys, and a log outlives the window the
/// person was promised. They keep only that such an event happened.
pub fn erased_at_identify(state: &RelayState, public_key: &str, sign_up_again: bool) -> bool {
    if public_key.starts_with("bot_") || !state.db.erased_account_remembered(public_key) {
        return false;
    }
    if sign_up_again {
        match state.db.forget_erased_account(public_key) {
            Ok(_) => tracing::info!("An erased account chose to sign up again here"),
            Err(e) => tracing::error!("erased accounts: could not forget an entry: {e}"),
        }
        return false;
    }
    tracing::info!("An erased account reconnected: told, not signed up");
    true
}

/// The answer to an identify from a key erased here earlier: the same `account_erased` the
/// erase itself ends with (account_erase.rs `carry_out`), with `earlier` set, so
/// the clients do what they already do for an erase: leave this server, never redial it by
/// themselves, and show the sentence that pressing Connect (or Enter) signs up again.
/// `partial` says whether the erase left anything of the account here, read from the tables
/// themselves (storage/account.rs `erase_left_rows`; review finding 16): a device that was
/// offline during an erase that did not finish is then told to erase again, as the erasing
/// device was, instead of being promised a fresh sign-up. `by_admin` is false even after an
/// admin's erase: the erased-accounts entry keeps only the day, never who asked.
pub fn erased_here_frame(state: &RelayState, public_key: &str) -> String {
    let msg = RelayMessage::AccountErased {
        to: public_key.to_string(),
        partial: state.db.erase_left_rows(public_key),
        earlier: true,
        by_admin: false,
    };
    serde_json::to_string(&msg).unwrap_or_default()
}

/// Say `erased_here_frame` on a socket that is not bound, then close it (review finding 10).
/// Leaving it open let it sit until the 30-second identify timeout, and a client that did not
/// know the message (the Tasks board) then retried every few seconds. Every client of ours
/// closes its own socket on this message anyway, so nothing waits on the relay keeping it open.
/// Used by relay.rs at the identify gate and where the name registration finds the erase.
pub async fn tell_erased_and_close<S>(ws_tx: &mut S, state: &RelayState, public_key: &str)
where
    S: futures::Sink<axum::extract::ws::Message> + Unpin,
{
    use futures::SinkExt;
    let frame = erased_here_frame(state, public_key);
    let _ = ws_tx.send(axum::extract::ws::Message::Text(frame.into())).await;
    let _ = ws_tx.close().await;
}

/// The erase is starting (account_erase.rs `carry_out`, the person's own erase or an admin's,
/// after its checks passed):
/// remember it FIRST. That is what makes the game join safe: every join checks again while it
/// holds the game world's write lock (msg_handlers.rs `handle_game_join`), and the erase takes
/// that lock only after this record (home_plots.rs `leave_world_for_erase`), so a join either
/// claimed its plot before the erase took the lock (and the erase then frees it) or sees this
/// record and is refused. The same holds for the name and the membership row on the identify
/// path (storage/erased_accounts.rs `register_name_unless_erased`). Kept even when part of the
/// erase then fails: the person is told to erase again, and until then their other devices are
/// not signed up again by themselves. A failure to remember is logged, never fatal: the erase
/// itself goes ahead.
pub fn remember_erase(state: &RelayState, public_key: &str) {
    if public_key.starts_with("bot_") {
        return;
    }
    if let Err(e) = state.db.remember_erased_account(public_key) {
        tracing::error!("erased accounts: could not remember an erase: {e}");
    }
}

/// A game join from a key erased here (home_plots.rs `refused_join` asks first, before
/// anything is spawned, and msg_handlers.rs `handle_game_join` asks again under the game
/// world's write lock): refused privately with the reason the erase itself uses
/// ("account_erased", `ERASED_SENTENCE`), so the game shows how to come back. Reachable from a
/// socket that was bound before the erase (another device of the account, still connected);
/// a new socket of an erased key is never bound (`erased_at_identify`). True when refused.
pub async fn refused_erased_join(state: &Arc<RelayState>, my_key: &str) -> bool {
    if my_key.starts_with("bot_") || !state.db.erased_account_remembered(my_key) {
        return false;
    }
    tracing::info!("Game: a join from an erased account was refused; nothing spawned");
    let denied = serde_json::json!({
        "type": "game_join_denied",
        "reason": "account_erased",
        "message": humanity_ship::ship_structure::ERASED_SENTENCE,
        "chat_unaffected": true,
    });
    crate::relay::handlers::msg_handlers::send_game_private(state, my_key, &denied).await;
    true
}

/// The sentence the erase receipt ends with: how long this server remembers the erase
/// (storage/erased_accounts.rs `erase_memory_sentence`, the words the person read before
/// pressing the button), with this server's real setting.
pub fn remembered_note(state: &RelayState) -> String {
    let days = state
        .db
        .get_server_settings()
        .map(|s| s.erased_accounts_ttl_days)
        .unwrap_or(crate::relay::storage::erased_accounts::DEFAULT_TTL_DAYS);
    crate::relay::storage::erased_accounts::erase_memory_sentence(days.max(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fresh_state(tag: &str) -> Arc<RelayState> {
        let db = crate::relay::storage::Storage::open_temp_dir(&format!("signups_{tag}"));
        Arc::new(RelayState::new(db))
    }

    /// The identify decision, case by case: a remembered key without the field is told and
    /// not signed up; with the field it is forgotten and proceeds; another key and a bot are
    /// never affected (a bot's entry, which `remember_erase` never writes, is put in by hand
    /// here to show the bot rule holds on its own).
    ///
    /// Seen red 2026-10-04 with the `bot_` check taken out of `erased_at_identify`: "a bot is
    /// never affected".
    #[test]
    fn the_identify_decision_for_remembered_other_and_bot_keys() {
        let state = fresh_state("decide");
        remember_erase(&state, "e1e1");
        assert!(erased_at_identify(&state, "e1e1", false), "a remembered key reconnecting is told, not signed up");
        assert!(erased_at_identify(&state, "e1e1", false), "and again: an automatic reconnect never forgets it");
        assert!(!erased_at_identify(&state, "f2f2", false), "another key is never affected");
        remember_erase(&state, "bot_helper");
        assert!(!state.db.erased_account_remembered("bot_helper"), "a bot's erase is not remembered");
        state.db.remember_erased_account("bot_helper").unwrap();
        assert!(!erased_at_identify(&state, "bot_helper", false), "a bot is never affected");
        assert!(!erased_at_identify(&state, "e1e1", true), "the person's Connect proceeds as a sign-up");
        assert!(!state.db.erased_account_remembered("e1e1"), "and forgets the entry");
        assert!(!erased_at_identify(&state, "e1e1", false), "after which it is an ordinary key");
    }

    /// The frame an erased key's identify is answered with is the clients' existing
    /// `account_erased`, addressed to that key, marked `earlier`, and `partial` exactly when
    /// the erase left rows of the account here (review finding 16): a finished erase is
    /// `partial: false`; one whose registration survived is `partial: true`, so the device
    /// that was offline is told to erase again, as the erasing device was.
    ///
    /// Seen red 2026-10-04 with `earlier: false` in `erased_here_frame`: "assertion `left ==
    /// right` failed / left: Object {\"earlier\": Bool(false), ...". And with `partial: false` put
    /// back (as on c0c04fc39), the second half: "an unfinished erase was answered as finished /
    /// left: Bool(false) / right: true".
    #[test]
    fn the_answer_is_the_existing_account_erased_message() {
        let state = fresh_state("frame");
        let v: serde_json::Value = serde_json::from_str(&erased_here_frame(&state, "abc")).unwrap();
        assert_eq!(v, serde_json::json!({ "type": "account_erased", "to": "abc", "partial": false, "earlier": true, "by_admin": false }));
        state.db.register_name("Left", "abc").unwrap();
        let v: serde_json::Value = serde_json::from_str(&erased_here_frame(&state, "abc")).unwrap();
        assert_eq!(v["partial"], true, "an unfinished erase was answered as finished");
    }

    /// Review finding 2: the log lines about erased accounts name no key, not even its first
    /// characters (a 48-bit prefix picks a key out of any list of known keys, and the log
    /// outlives the window the person was promised). Read from the source: every log call in
    /// this file's erase paths, the erase itself (msg_handlers.rs `handle_account_delete`, and
    /// all of account_erase.rs: the steps both erases share, and an admin's erase of someone
    /// else, blocking-and-safe-mode.md 10i), what it calls to take the account out of the world
    /// (home_plots.rs `leave_world_for_erase`) and to pass on the person's profile withdrawal
    /// (profile.rs `withdraw_on_erase`, BUG-191),
    /// and the teardown that runs when the erasing client closes its socket a moment later
    /// (relay.rs, from "Another socket for this identity is still open" to the departure),
    /// which names nobody since 2026-12-08 (tests/relay_log_privacy_lint.rs holds every relay log
    /// line to that; until then it named whoever left through `log_name_for`, "an erased account"
    /// for a key erased here).
    /// Both `tracing::info!(...)` and the bare `info!(...)` relay.rs uses are read, and a call
    /// names the key when any name in it (outside a string, or captured inside one as
    /// `{name}`) is `key` or ends in `_key`, or it calls `short(`.
    ///
    /// Seen red 2026-10-04 with four characters of the key put back into the reconnect line:
    /// "a log line about an erased account names the key: [\"tracing::info!(\\\"An erased
    /// account {} reconnected: told, not signed up\\\", &public_key[..4.min(public_key.len())])\"]".
    /// And seen red 2026-10-04 on 8695b08d4 once the scan read the erase's callees and the
    /// teardown: "a log line about an erased account names the key: [\"leave_world_for_erase:
    /// info!(\\\"Game: player {} left (entity {}): their account is being erased\\\", key,
    /// entity_id)\", \"teardown: debug!(\\\"socket {my_conn_id} for {my_key} closed; ...\\\")\",
    /// ..., \"teardown: info!(\\\"Peer disconnected: {my_key}\\\")\"]".
    #[test]
    fn sign_up_logs_never_name_the_key() {
        let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT"));
        let read = |p: &str| std::fs::read_to_string(root.join(p)).unwrap().replace("\r\n", "\n");
        let own = read("src/relay/handlers/sign_ups.rs");
        let own = &own[..own.find("#[cfg(test)]").unwrap()];
        // The erase paths: everything after the per-IP cap (whose own warning, about a NEW
        // identity being refused, is not about an erased account).
        let erase_paths = &own[own.find("pub fn erased_at_identify").unwrap()..];
        let body = |src: &'static str, start: &str| -> String {
            let text = read(src);
            let from = &text[text.find(start).unwrap_or_else(|| panic!("{start} not in {src}"))..];
            from[..from.find("\n}\n").unwrap()].to_string()
        };
        let erase = body("src/relay/handlers/msg_handlers.rs", "pub async fn handle_account_delete");
        let shared = read("src/relay/handlers/account_erase.rs");
        let shared = shared.split("#[cfg(test)]").next().unwrap();
        // What the person's own erase calls first: passing on their profile's withdrawal (BUG-191).
        let withdraw = body("src/relay/handlers/profile.rs", "pub async fn withdraw_on_erase");
        let erase = format!("{erase}\n{shared}\n{withdraw}");
        let leave = body("src/relay/handlers/home_plots.rs", "pub async fn leave_world_for_erase");
        let relay = read("src/relay/relay.rs");
        let teardown = &relay[relay.find("// ── Another socket for this identity is still open ──").unwrap()..];
        let teardown = &teardown[..teardown.find("// Auto-lockdown with grace period").unwrap()];
        let mut calls = Vec::new();
        for (region, src) in [("sign_ups", erase_paths), ("erase", &erase[..]), ("leave_world_for_erase", &leave[..]), ("teardown", teardown)] {
            let mut found = 0;
            let mut rest = src;
            loop {
                // The next log macro: `info!(` and its kin, with or without `tracing::`.
                let next = ["info!(", "warn!(", "error!(", "debug!(", "trace!("]
                    .iter()
                    .filter_map(|m| {
                        let mut from = 0;
                        while let Some(i) = rest[from..].find(m) {
                            let at = from + i;
                            let prev = rest[..at].chars().last();
                            if !prev.is_some_and(|c| c.is_alphanumeric() || c == '_') {
                                return Some(at);
                            }
                            from = at + m.len();
                        }
                        None
                    })
                    .min();
                let Some(at) = next else { break };
                let call = &rest[at..];
                // To the parenthesis that closes the macro's own, skipping string contents
                // (a call can end in "),", as a match arm does, or hold ", " in its text).
                let open = call.find('(').unwrap();
                let (mut depth, mut in_str, mut prev, mut end) = (0i32, false, ' ', call.len());
                for (i, c) in call[open..].char_indices() {
                    match c {
                        '"' if prev != '\\' => in_str = !in_str,
                        '(' if !in_str => depth += 1,
                        ')' if !in_str => {
                            depth -= 1;
                            if depth == 0 {
                                end = open + i + 1;
                                break;
                            }
                        }
                        _ => {}
                    }
                    prev = c;
                }
                calls.push(format!("{region}: {}", &call[..end]));
                found += 1;
                rest = &call[end..];
            }
            assert!(found >= 1, "the scan found no log call in {region}");
        }
        assert!(calls.len() >= 9, "the scan found only {} log calls: {calls:?}", calls.len());
        // The names a call uses: identifiers outside strings, and `{name}` captures inside them.
        let names = |call: &str| -> Vec<String> {
            let (mut out, mut in_str, mut word, mut prev) = (Vec::new(), false, String::new(), ' ');
            let mut capture = false;
            for c in call.chars() {
                if c == '"' && prev != '\\' {
                    in_str = !in_str;
                } else if in_str && c == '{' {
                    capture = true;
                    word.clear();
                } else if c.is_alphanumeric() || c == '_' {
                    if !in_str || capture {
                        word.push(c);
                    }
                } else {
                    if !word.is_empty() && (!in_str || capture) {
                        out.push(std::mem::take(&mut word));
                    }
                    word.clear();
                    capture = false;
                }
                prev = c;
            }
            if !word.is_empty() {
                out.push(word);
            }
            out
        };
        let naming: Vec<&String> = calls
            .iter()
            .filter(|c| c.contains("short(") || names(c).iter().any(|n| n == "key" || n.ends_with("_key")))
            .collect();
        assert!(naming.is_empty(), "a log line about an erased account names the key: {naming:?}");
    }

    /// Review of BUG-135 option 2, second round, finding 8: every write the identify path makes
    /// for a key checks the erase in the same step, and a refusal tells and closes before the
    /// socket is bound, like the identify gate. The link code (which registers the key under a
    /// name and copies the creator's role) goes through `redeem_link_code_unless_erased`; the
    /// member row goes through `join_server_unless_erased` BEFORE the peer is inserted, so a
    /// refusal there has nothing bound to take back.
    ///
    /// Seen red 2026-10-04 on 8695b08d4: "relay.rs redeems a link code without checking the
    /// erase in the same step".
    #[test]
    fn every_identify_write_checks_the_erase_and_a_refusal_closes_before_binding() {
        let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT"));
        let src = std::fs::read_to_string(root.join("src/relay/relay.rs")).unwrap().replace("\r\n", "\n");
        assert!(!src.contains("state.db.redeem_link_code(code"), "relay.rs redeems a link code without checking the erase in the same step");
        // The refusal: from the call to the arm (or block) that answers it, to its closing brace.
        let refusal = |call: &str, answer: &str| -> (usize, String) {
            let at = src.find(call).unwrap_or_else(|| panic!("relay.rs does not call {call}"));
            let arm = &src[at..];
            let arm = &arm[arm.find(answer).unwrap_or_else(|| panic!("no {answer} after {call}"))..];
            (at, arm[..arm.find('}').unwrap()].to_string())
        };
        let bind = src.find("state.peers.write().await.insert(public_key.clone(), peer);").expect("the bind");
        for (call, answer) in [
            ("redeem_link_code_unless_erased(code, &public_key)", "LinkRedeemed::ErasedHere"),
            ("sign_ups::join_as_member(&state, &public_key, &final_name)", "{"),
        ] {
            let (at, arm) = refusal(call, answer);
            assert!(arm.contains("tell_erased_and_close(") && arm.contains("return;"), "a refusal from {call} does not tell and close: {arm}");
            assert!(at < bind, "{call} runs after the socket is bound, so a refusal there leaves it bound");
        }
        // And the member row itself is written only through the checked step.
        let own = std::fs::read_to_string(root.join("src/relay/handlers/sign_ups.rs")).unwrap().replace("\r\n", "\n");
        let join = &own[own.find("pub fn join_as_member").unwrap()..];
        let join = &join[..join.find("\n}\n").unwrap()];
        assert!(join.contains("join_server_unless_erased(public_key, member_name)") && !join.contains("db.join_server("), "join_as_member writes the member row without checking the erase");
    }

    /// Review finding 11: a game join checks the erase again while it holds the game world's
    /// write lock, before it claims a plot. The erase records first and takes that lock only
    /// after, so a join whose first check came before the record cannot claim a plot for the
    /// erased key. Read from the source: the order in `handle_game_join`.
    ///
    /// Seen red 2026-10-04 with the check under the lock taken out (as on c0c04fc39):
    /// "handle_game_join does not check the erase again under the world lock before
    /// assign_home".
    #[test]
    fn the_game_join_checks_the_erase_again_under_the_world_lock() {
        let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT"));
        let src = std::fs::read_to_string(root.join("src/relay/handlers/msg_handlers.rs")).unwrap().replace("\r\n", "\n");
        let join = &src[src.find("pub async fn handle_game_join").unwrap()..];
        let lock = join.find("let mut world = state.game_world.write().await;").expect("the join takes the write lock");
        let assign = join.find("world.assign_home(").expect("the join looks up their home");
        let check = join[lock..].find("erased_account_remembered(my_key)").map(|i| lock + i);
        assert!(
            check.is_some_and(|c| c < assign),
            "handle_game_join does not check the erase again under the world lock before assign_home"
        );
        // And the erase records before it takes that lock: the steps both erases share
        // (account_erase.rs `carry_out`, called by the person's own erase and an admin's).
        let shared = std::fs::read_to_string(root.join("src/relay/handlers/account_erase.rs")).unwrap().replace("\r\n", "\n");
        let erase = &shared[shared.find("pub async fn carry_out").unwrap()..];
        let record = erase.find("sign_ups::remember_erase(").expect("the erase records");
        let leave = erase.find("leave_world_for_erase(").expect("the erase leaves the world");
        assert!(record < leave, "the erase takes the world lock before it records");
    }

    /// The identify path writes the name and the membership row only through the checked
    /// steps (storage/erased_accounts.rs, review finding 12), and answers a refusal there by
    /// telling and closing, as the identify gate does (finding 10).
    ///
    /// Seen red 2026-10-04 with relay.rs calling the plain `register_name` again (as on
    /// c0c04fc39): "relay.rs registers a name without checking the erase in the same step".
    #[test]
    fn the_identify_path_registers_only_through_the_checked_steps() {
        let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT"));
        let src = std::fs::read_to_string(root.join("src/relay/relay.rs")).unwrap().replace("\r\n", "\n");
        assert!(!src.contains("state.db.register_name(name, &public_key)"), "relay.rs registers a name without checking the erase in the same step");
        assert!(!src.contains("state.db.join_server(&public_key"), "relay.rs makes a member row without checking the erase in the same step");
        assert!(src.contains("register_name_unless_erased(name, &public_key)"));
        // The member row: sign_ups.rs `join_as_member` (moved there 2026-10-04), checked by
        // `every_identify_write_checks_the_erase_and_a_refusal_closes_before_binding`.
        assert!(src.contains("sign_ups::join_as_member(&state, &public_key, &final_name)"));
        let gate = &src[src.find("sign_ups::erased_at_identify(").unwrap()..];
        let gate = &gate[..gate.find('}').unwrap()];
        assert!(gate.contains("tell_erased_and_close(") && gate.contains("return;"), "the identify gate leaves the refused socket open: {gate}");
    }

    /// NEW ACCOUNTS FROM ONE ADDRESS (2026-12-24): five an hour come straight in, each further one with a
    /// puzzle, one bit harder at the tenth, the twentieth and so on, and past a hundred none. A key counted
    /// already, one with an account here and a bot are asked for nothing, and another address has a count of
    /// its own.
    #[test]
    fn past_five_new_accounts_an_hour_an_address_answers_a_puzzle_and_past_a_hundred_none_comes_in() {
        let state = fresh_state("new_accounts");
        let ip = "10.0.0.1";
        let asked: Vec<Option<u8>> = (0..100)
            .map(|n| {
                let key = format!("new{n}");
                let asked = puzzle_for_new(&state, ip, &key);
                assert_eq!(new_account(&state, ip, &key, asked.is_some()), NewAccount::In, "new account {n}");
                asked
            })
            .collect();
        let of = |bits: Option<u8>| asked.iter().filter(|a| **a == bits).count();
        assert_eq!([None, Some(12), Some(13), Some(14), Some(15), Some(16)].map(of), [5, 4, 10, 20, 40, 21], "{asked:?}");
        assert_eq!(new_account(&state, ip, "new100", true), NewAccount::TooMany, "the hundred and first, puzzle or not");
        assert_eq!(puzzle_for_new(&state, ip, "new100"), None, "nobody's device works for a refusal");
        assert_eq!((puzzle_for_new(&state, ip, "new7"), new_account(&state, ip, "new7", false)), (None, NewAccount::In), "counted already");
        state.db.register_name("Known", "known_key").unwrap();
        for key in ["known_key", "bot_helper"] {
            assert_eq!((puzzle_for_new(&state, ip, key), new_account(&state, ip, key, false)), (None, NewAccount::In), "{key}");
        }
        assert_eq!((puzzle_for_new(&state, "10.0.0.2", "else"), new_account(&state, "10.0.0.2", "else", false)), (None, NewAccount::In), "another address");
    }

    /// ANY NUMBER ASKED AT ONCE, while the address had made none: each is asked for its proof with no puzzle, and
    /// still only five come in without one.
    #[test]
    fn a_hundred_at_the_same_moment_do_not_slip_past_the_puzzle() {
        let state = fresh_state("new_at_once");
        let keys: Vec<String> = (0..100).map(|n| format!("new{n}")).collect();
        assert!(keys.iter().all(|k| puzzle_for_new(&state, "10.0.0.1", k).is_none()), "nothing is counted for a claim");
        let came: Vec<NewAccount> = keys.iter().map(|k| new_account(&state, "10.0.0.1", k, false)).collect();
        assert_eq!(came.iter().filter(|c| **c == NewAccount::In).count(), 5);
        assert_eq!(came[99], NewAccount::Puzzle(12), "and the others are asked");
    }

    /// A SERVER'S OWNER SETS BOTH NUMBERS: 0 asks every newcomer, and the free ones are never more than the most.
    #[test]
    fn the_owner_sets_how_many_new_accounts() {
        let set = |free: u32, most: u32| FloodSettings { new_accounts_per_hour: free, new_accounts_most_per_hour: most, ..Default::default() }.in_range();
        assert_eq!((next(0, &set(0, 100)), next(1, &set(0, 100))), (NewAccount::Puzzle(12), NewAccount::Puzzle(13)));
        assert_eq!((next(2, &set(50, 3)), next(3, &set(50, 3))), (NewAccount::In, NewAccount::TooMany));
        let far = set(9_999_999, 9_999_999);
        assert_eq!((far.new_accounts_per_hour, far.new_accounts_most_per_hour), (1_000, 1_000));
        assert_eq!(set(0, 0).new_accounts_most_per_hour, 1, "a server nobody new can join is another setting");
    }

    /// THE NEW-IDENTITY TABLE IS BOUNDED, AND FULL IT LOCKS NOBODY OUT (BUG-434; the review of
    /// 2026-11-29). The onion door counts each Tor circuit as an address of its own, and a circuit
    /// is cheap, so a table that kept every address for ever could be grown by anyone. Full of
    /// addresses all active in the hour (an attacker's circuits, or the /64s of one IPv6 /48), a
    /// newcomer, a clearnet address or another /64, still gets a count of its own: the least
    /// recently active address is dropped for it, and counted. That newcomer's own five an hour (without
    /// a puzzle) still hold; twenty newcomers in a row are each taken in; the table never grows past its size;
    /// an hour on, the quiet addresses go without a drop.
    ///
    /// Seen red 2026-11-29 against the first version (a full table's newcomers shared one overflow
    /// count, five an hour among all of them): "a newcomer is never refused for other addresses'
    /// accounts: newcomer 0 (203.0.113.100)".
    #[test]
    fn a_full_new_identity_table_drops_its_oldest_and_locks_nobody_out() {
        let t0 = Instant::now();
        let at = |s: u64| t0 + std::time::Duration::from_secs(s);
        let mut table = NewIdentities::default();
        let over = |table: &mut NewIdentities, cap: usize, ip: &str, key: &str, now: Instant| table.come(cap, ip, key, false, &FloodSettings::default(), now) != NewAccount::In;
        for n in 0..3u64 {
            assert!(!over(&mut table, 3, &format!("fc00:dead:beef:4dad::{n}"), &format!("k{n}"), at(n)));
        }
        // Full, every entry active in the hour: the clearnet newcomer has a count of its own (the
        // oldest, circuit ::0, made room for it), and its own five an hour hold.
        for n in 0..5 {
            assert!(!over(&mut table, 3, "203.0.113.7", &format!("c{n}"), at(10)), "the newcomer's own key {n}");
        }
        assert!(over(&mut table, 3, "203.0.113.7", "c5", at(10)), "a newcomer's own five an hour still hold");
        for n in 0..20u64 {
            let ip = format!("203.0.113.{}", 100 + n);
            assert!(!over(&mut table, 3, &ip, &format!("n{n}"), at(20 + n)), "a newcomer is never refused for other addresses' accounts: newcomer {n} ({ip})");
        }
        assert_eq!((table.tracked(), table.evicted()), (3, 21), "the table never grows past its size, and each drop is counted");
        // An hour on, the quiet addresses are swept before anyone is dropped.
        let dropped = table.evicted();
        assert!(!over(&mut table, 3, "2001:db8:9::/64", "v6", at(NEW_ID_WINDOW_SECS + 100)));
        assert_eq!(table.evicted(), dropped, "quiet addresses go without a drop");
        assert_eq!(table.tracked(), 1);
    }
}
