//! Block (step C of docs/design/blocking-and-safe-mode.md, section 10d, 2026-10-09): the native
//! client's half that touches the app state and the socket. The list itself is
//! src/net/block_list.rs.
//!
//! WHAT BLOCK DOES, at once and with no confirmation (it is undoable):
//! 1. adds their identity key, never a name, to the block list, with the date;
//! 2. takes back every pass we gave them (`cert_revoke` for each serial, step A) and every building
//!    permit, our follow, our "People I choose" ticks for them (10c-ii) and any request of theirs, on
//!    the server we are on now; on every other server the same happens as its store is next opened
//!    (`catch_up`).
//!    Under the safe defaults the relay then refuses their messages, calls and gifts by itself;
//! 3. hides everything from them on every path in section 4.5's client column: DMs, knocks,
//!    follow notices and contact requests are dropped before they are stored or notified
//!    (`screens_dm`); posts, replies, reactions and typing in channels and groups are hidden by
//!    key (`screens_out`, `hides_message`, `visible_reactions`); call rings are ignored with no
//!    reject sent, direct-connection offers are never answered (`screens_out`, and the offer
//!    gate in frame_ws_poll_offers.rs);
//! 4. says one line, `blocked_line`. Nothing is ever sent to the blocked person (4.7): not an
//!    unfollow notice, not a call hangup.
//!
//! Unblock takes them off the list. It does not follow them again or give a pass: becoming
//! friends again is a fresh follow or contact request. The pass THEY gave us is kept through
//! both: it is theirs to withdraw.
//!
//! Our other devices learn either through the servers (2026-12-24, BUG-437): each keeps a sealed
//! copy of the whole list it cannot read (relay/handlers/block_lists.rs), says what it holds at
//! every sign-in and whenever that changes (`on_held`), and is sent this device's list when that
//! holds more (`tell_servers`). So a block made with no server connected, or years before a phone was
//! set up from the recovery phrase, holds there too. The echo of our own follow or pass from before the
//! last time we blocked them, sent by a device that had not heard of it yet or read by one set up
//! since, does not bring it back, and the pass is withdrawn (`void_since_a_block`): unblocking gives
//! nothing back, on any device. A server that cannot give the list is named to the person
//! (`say_unread`), never taken to hold none.
//!
//! In the game (2026-10-10), a blocked player's figure and name are not drawn (`hides_player`, read by the figure pass in
//! lib.rs and by `net_route::nameplate_labels`). They still stand there; only we stop seeing them. The relay names a player to us,
//! with their key, only if they let us know who they are; anyone else is a code of the server's (2026-12-25,
//! docs/design/names-in-the-world.md), and is blocked by that ([`block_person`]). Once a key comes with the code, whichever was
//! blocked or unblocked last holds for both ([`who_is_who`]).
//!
//! The message pump (frame_ws_poll.rs) reaches this file through `screens_out` on the line that
//! reads each frame; it sits at its file-size budget, so nothing more goes there.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

use humanity_core::i18n;
use humanity_core::person::Person;
use crate::gui::GuiState;
use crate::net::block_list::{id_of, BlockList};
use crate::net::dm_pq::DmInner;
use crate::net::dm_store::{DmStore, SentPass};

/// The one line Block shows (10d, word for word).
pub(crate) fn blocked_line() -> &'static str {
    i18n::t("chat.safety.blocked_line")
}

/// The line Unblock shows.
pub(crate) fn unblocked_line() -> &'static str {
    i18n::t("chat.safety.unblocked_app")
}

fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// Make sure the block list of the identity unlocked now is loaded (and reload it when another
/// identity has been unlocked since). False while there is no identity to key it by.
pub(crate) fn ensure_block_list(gs: &mut GuiState) -> bool {
    if gs.profile.profile_public_key.is_empty() {
        return false;
    }
    if gs.chat.block_list.as_ref().is_some_and(|l| l.identity() == gs.profile.profile_public_key) {
        return true;
    }
    let Some(keys) = gs.identity.identity_keys.as_ref() else { return false };
    let list = BlockList::load(keys, &gs.profile.profile_public_key);
    if list.lost_here() {
        gs.shell.pending_notices.push(i18n::t("safety.blocked_lost").to_string());
    }
    gs.chat.block_list = Some(list);
    true
}

/// Is `key` someone we blocked? Never our own key, never an empty one. Read on every message
/// drawn, so it does no loading (`ensure_block_list` runs with the DM store, engine/dm.rs).
pub(crate) fn is_blocked(gs: &GuiState, key: &str) -> bool {
    !key.is_empty() && key != gs.profile.profile_public_key && gs.chat.block_list.as_ref().is_some_and(|l| l.is_blocked(key))
}

/// Have we blocked `key` at any time since `ts`, unblocked again or not? A note of ours from before
/// then gives them nothing.
pub(crate) fn blocked_since(gs: &GuiState, key: &str, ts: u64) -> bool {
    gs.chat.block_list.as_ref().is_some_and(|l| l.blocked_since(key, ts))
}

/// The date of something we give `key` now: now, or just after the last time we blocked them when a
/// device of ours whose clock runs ahead made that block, or [`blocked_since`] would void it.
pub(crate) fn date_for(gs: &GuiState, key: &str) -> u64 {
    gs.chat.block_list.as_ref().map_or(now_ms(), |l| l.after_block(key, now_ms()))
}

/// Is `p`, met in a server's world, somebody we blocked: by the server's code for them, or by their key, if we know it?
pub(crate) fn is_blocked_person(gs: &GuiState, p: &Person) -> bool {
    is_blocked(gs, &p.who) || p.key.as_deref().is_some_and(|k| is_blocked(gs, k))
}

/// Is `player` someone we blocked? Their figure is not drawn and their name is not shown in the
/// game (section 4.5, "Game figure and name"). They still stand there: this only stops us seeing
/// them. While this app has not got their whole key yet, whoever's begins like a blocked one is not drawn either: it asks for it
/// (engine/whose_key.rs) and knows a moment later. Somebody the relay has not told of yet, or not whom, is drawn.
/// A visitor is not drawn either where this person switched visitors off (Settings > Safety).
pub(crate) fn hides_player(gs: &GuiState, player: &crate::net::sync::RemotePlayer) -> bool {
    hides(gs, &player.person, player.is.as_ref())
}

/// The same of somebody the relay has just told of.
pub(crate) fn hides(gs: &GuiState, person: &Person, is: Option<&humanity_protocol::did::WhoIs>) -> bool {
    (person.visitor && !gs.prefs.settings.see_visitors) || looks_blocked(gs, person, is)
}

/// Blocked, or perhaps: until their whole key says it.
pub(crate) fn looks_blocked(gs: &GuiState, person: &Person, is: Option<&humanity_protocol::did::WhoIs>) -> bool {
    is_blocked_person(gs, person) || person.key.is_none() && is.is_some_and(|is| may_be_blocked(gs, is))
}

/// Whether `who` may be somebody we blocked: only their whole key says it.
pub(crate) fn may_be_blocked(gs: &GuiState, who: &humanity_protocol::did::WhoIs) -> bool {
    gs.chat.block_list.as_ref().is_some_and(|l| l.may_have(&who.starts))
}

/// Can `key` be blocked: somebody else, and a person. A server's bot is no person and has no key of
/// its own (`bot_...`); its lines are the server's.
pub(crate) fn blockable(gs: &GuiState, key: &str) -> bool {
    !key.is_empty() && key != gs.profile.profile_public_key && !key.starts_with("bot_")
}

// ── The paths in (section 4.5's client column) ──────────────────────────────────────────────

/// THE arrival rule for a verified DM, before anything is stored, listed or notified (engine/dm.rs
/// `ingest_dm`): anything a blocked key sent (a message, a knock, a follow notice, a pass, a contact
/// request) is dropped. True when the DM was taken here.
pub(crate) fn screens_dm(gs: &mut GuiState, inner: &DmInner) -> bool {
    if !void_since_a_block(gs, inner) {
        return inner.from != gs.profile.profile_public_key && is_blocked(gs, &inner.from);
    }
    if let Some(store) = gs.chat.dm_store.as_mut() {
        withdraw_the_pass(store, inner);
        store.save();
        crate::engine::dm::send_pending_withdrawals(gs);
    }
    true
}

/// The same rule on a parked server's store (engine/bg_connections.rs), whose withdrawals wait in it
/// until that server is the active one. The caller saves. True when the DM was taken.
pub(crate) fn screens_dm_parked(gs: &mut GuiState, store: &mut DmStore, inner: &DmInner) -> bool {
    ensure_block_list(gs);
    if !void_since_a_block(gs, inner) {
        return inner.from != gs.profile.profile_public_key && is_blocked(gs, &inner.from);
    }
    withdraw_the_pass(store, inner);
    true
}

/// Is `inner` our own follow, pass or contact request for someone we have blocked since, unblocked
/// again or not: from a device that had not heard of the block yet, or read in the mailbox by one set
/// up later? The block ended it. Any other self-copy, such as our own words to them, goes on as usual.
fn void_since_a_block(gs: &GuiState, inner: &DmInner) -> bool {
    use crate::net::dm_pq::{CTL_FOLLOW, CTL_FRIEND_CERT};
    let gives = matches!(inner.text.as_str(), CTL_FOLLOW | CTL_FRIEND_CERT) || inner.text.starts_with(crate::net::reach::CONTACT_REQUEST_MARKER);
    gives && inner.from == gs.profile.profile_public_key && blocked_since(gs, &inner.to, inner.ts)
}

/// Queue the withdrawal of the pass `inner` gave, if it gave one: the device that gave it may be gone.
fn withdraw_the_pass(store: &mut DmStore, inner: &DmInner) {
    let pass = inner.cert.clone().or_else(|| crate::net::reach::parse_contact_request_text(&inner.text).map(|(_, pass)| pass));
    if let Some(Ok((given, _))) = pass.as_deref().map(humanity_protocol::pq_crypto::parse_friend_cert) {
        store.withdraw_serial(&given.serial);
    }
}

/// THE message-pump rule (frame_ws_poll.rs, on the line that reads each frame): frames from a
/// blocked key dropped before the pump acts on them. A channel post (so no unread dot and no
/// mention ding; one already in the list is hidden by `hides_message`), typing, a reaction, a
/// call ring or any call control (ignored silently: the busy auto-reject is never sent), and a
/// direct-connection or call signal (never answered). True = drop it.
pub(crate) fn screens_out(gs: &GuiState, frame: &serde_json::Value) -> bool {
    let kind = frame.get("type").and_then(|t| t.as_str());
    if !matches!(kind, Some("chat" | "typing" | "reaction" | "voice_call" | "webrtc_signal")) {
        return false;
    }
    frame.get("from").and_then(|f| f.as_str()).is_some_and(|from| is_blocked(gs, from))
}

/// Hide a message whose author we blocked: in a channel, a group, a Commons view or a DM
/// conversation (our own words to them stay).
pub(crate) fn hides_message(gs: &GuiState, m: &crate::gui::ChatMessage) -> bool {
    is_blocked(gs, &m.sender_key)
}

/// A message's reactions without those of people we blocked (borrowed as-is when there are none).
pub(crate) fn visible_reactions<'a>(gs: &GuiState, reactions: &'a HashMap<String, Vec<String>>) -> Cow<'a, HashMap<String, Vec<String>>> {
    if !reactions.values().flatten().any(|k| is_blocked(gs, k)) {
        return Cow::Borrowed(reactions);
    }
    let mut kept = reactions.clone();
    for keys in kept.values_mut() {
        keys.retain(|k| !is_blocked(gs, k));
    }
    kept.retain(|_, keys| !keys.is_empty());
    Cow::Owned(kept)
}

// ── Block and Unblock ───────────────────────────────────────────────────────────────────────

/// Block `key` (every Block button but the one in the world). No confirmation: it is undoable.
pub(crate) fn block(gs: &mut GuiState, key: &str) {
    let (name, known) = crate::engine::reach::member_name(gs, key);
    block_as(gs, key, if known { &name } else { "" });
}

/// Block `p`, met in a server's world: by their key and the server's code for them, or by that code alone when they do not let
/// us know who they are.
pub(crate) fn block_person(gs: &mut GuiState, p: &Person) {
    block_as(gs, p.key.as_deref().unwrap_or(&p.who), p.called());
    same_person(gs, p);
}

/// Of whoever is in view with their key, the ones whose key and code are not both blocked, or not both free: made so. Every
/// frame in the shared world (engine/frame_copresence.rs): a block in chat holds in the world as well, and the other way round.
pub(crate) fn who_is_who(gs: &mut GuiState, world: &hecs::World) {
    let Some(list) = gs.chat.block_list.as_ref() else { return };
    let apart = |r: &crate::net::sync::RemotePlayer| r.person.key.as_deref().is_some_and(|key| list.apart(&r.person.who, key));
    let them: Vec<Person> = world.query::<&crate::net::sync::RemotePlayer>().iter().filter(|r| apart(r)).map(|r| r.person.clone()).collect();
    for p in them {
        same_person(gs, &p);
    }
}

fn same_person(gs: &mut GuiState, p: &Person) {
    let (Some(key), Some(list)) = (&p.key, gs.chat.block_list.as_mut()) else { return };
    if list.same(&p.who, key, p.called(), now_ms()) {
        act(gs, key);
    }
}

/// The list has changed, about `key`: do all that this means.
fn act(gs: &mut GuiState, key: &str) {
    if let Some(list) = gs.chat.block_list.as_ref() {
        list.save();
    }
    sweep(gs);
    if is_blocked(gs, key) {
        forget_given(gs, key);
        forget_live(gs, key);
    }
    crate::engine::dm::rebuild_dm_sidebar(gs);
    tell_servers(gs);
}

/// Block whoever `key` belongs to, who goes by `name`, if that is known.
fn block_as(gs: &mut GuiState, key: &str, name: &str) {
    if !blockable(gs, key) {
        return;
    }
    if !ensure_block_list(gs) {
        gs.shell.pending_notices.push(i18n::t("chat.safety.block_locked").to_string());
        return;
    }
    let given = gs.chat.dm_store.as_ref().map_or(0, |s| s.given_at(key)).max(crate::engine::bg_connections::given_at(gs, key));
    let Some(list) = gs.chat.block_list.as_mut() else { return };
    if !list.block(key, name, now_ms().max(given.saturating_add(1))) {
        return; // already blocked
    }
    act(gs, key);
    gs.shell.pending_notices.push(blocked_line().to_string());
}

/// Unblock `key` (the DM header, the profile). Nothing is given back: no follow, no pass.
pub(crate) fn unblock(gs: &mut GuiState, key: &str) {
    unblock_listed(gs, &id_of(key));
}

/// [`unblock`] for a person of Settings > Safety > Blocked people, by the list's id for them.
pub(crate) fn unblock_listed(gs: &mut GuiState, id: &str) {
    if !ensure_block_list(gs) {
        return;
    }
    let Some(list) = gs.chat.block_list.as_mut() else { return };
    if !list.unblock(id, now_ms()) {
        return;
    }
    act(gs, "");
    gs.shell.pending_notices.push(unblocked_line().to_string());
}

/// What a block made at `at` takes back on one server's store: every pass and building permit we gave
/// them (their serials join the withdrawals waiting for the relay), our follow, our "People I choose"
/// ticks for them (10c-ii: cleared as of then, so Unblock and a fresh friendship start clean, with any
/// choice note for them still waiting to go out, 10o O4), an Unfollow of them still waiting (10o O3:
/// nothing is sent to someone blocked, and my other devices learn of the block), the notes about files
/// still waiting to go to them, and their entry in Requests. While the block stands (`blocked`) all of it goes. Once lifted, only what is from up to
/// `at`: this device may hear of the block long after the person gave them something again. So it can
/// be done again at any time, and nothing needs to remember that it was. Each thing goes by its own date,
/// but a pass of whatever date goes with the follow it stood on, since my devices renew passes by
/// themselves, and none stays that allows more than the choice left for them. True when anything changed
/// (the caller saves). `DmStore::people` names everyone this could change.
fn enforce_on_store(store: &mut DmStore, key: &str, at: u64, blocked: bool) -> bool {
    let until = if blocked { u64::MAX } else { at };
    let mut changed = store.clear_ticks(key, at, until);
    let ended = store.befriended_at(key) <= until;
    if ended {
        // Their pass "changed on my other device" (10m R3) because that one blocked them: a friendship
        // begun again starts without the mark.
        changed |= store.clear_changed_elsewhere(key);
    }
    let unfollow = ended && store.is_following(key);
    if unfollow {
        store.set_following(key, false);
        changed = true;
    }
    let may = store.intended_may_wire(key);
    let stands = |p: &SentPass| !unfollow && p.at > until && !crate::net::reach::grants_beyond(&p.may, &may);
    changed |= !store.withdraw_passes_to_except(key, stands).is_empty();
    changed |= !store.take_back_permits(key, |given| given.at > until).is_empty();
    changed |= store.drop_file_notes(key, until);
    if store.pending_follows().iter().any(|u| u.peer == key && u.at <= until) {
        changed |= store.drop_pending_follow(key);
    }
    if store.requests().iter().any(|r| r.key == key && r.ts <= until) {
        changed |= store.remove_request(key).is_some();
    }
    changed
}

/// After every change of the list, as a server signs us in, and on every member list (engine/dm.rs
/// `sweep_friend_passes`): take back on THIS server what a block made elsewhere (on another server, or
/// on another device) could not. One made and lifted again while this device was off counts too:
/// unblocking gives nothing back.
pub(crate) fn sweep(gs: &mut GuiState) {
    if !crate::engine::dm::ensure_dm_store(gs) {
        return; // not on a server yet: the next member list does it
    }
    let (Some(list), Some(store)) = (gs.chat.block_list.as_ref(), gs.chat.dm_store.as_mut()) else { return };
    if act_on(list, store) {
        store.save();
        crate::engine::dm::send_pending_withdrawals(gs);
        crate::engine::dm::refresh_social_mirrors(gs);
    }
}

/// [`sweep`] for a server's store as it is opened, the active one's (engine/dm.rs `ensure_dm_store`) or
/// a parked one's (engine/bg_connections.rs `bg_dm_store`): the block may have been made while the app
/// was not on that server. True when the store changed (the caller saves).
pub(crate) fn catch_up(gs: &GuiState, store: &mut DmStore) -> bool {
    gs.chat.block_list.as_ref().is_some_and(|list| act_on(list, store))
}

/// Take back in `store` what everyone ever blocked was given before that. True when the store changed.
fn act_on(list: &BlockList, store: &mut DmStore) -> bool {
    let dates = list.dates();
    let mut changed = false;
    for key in store.people() {
        if let Some(at) = dates.get(&id_of(&key)) {
            changed |= enforce_on_store(store, &key, *at, list.is_blocked(&key));
        }
    }
    changed
}

/// Forget what is on no server's store of what `sweep` has just taken back from `key`: a pass, a request
/// or a building permit still waiting for its answer (10m R6), which then records nothing, and, when
/// nothing we gave them stands, their place on the protected setup's approved list (step G; befriending
/// them again needs its PIN).
fn forget_given(gs: &mut GuiState, key: &str) {
    let store = gs.chat.dm_store.as_ref();
    let permit = |serial: &str| store.is_some_and(|s| s.permits_given().iter().any(|p| p.serial == serial && p.state.may_stand()));
    gs.homes.household.on_their_way.retain(|p| p.peer != key || permit(&p.serial));
    let waiting = store.map_or(&[][..], |s| s.passes_unanswered_to(key));
    gs.chat.pending_puts.drop_withdrawn(key, |serial| waiting.iter().any(|p| p.serial == serial));
    if waiting.is_empty() && !store.is_some_and(|s| s.is_following(key) || s.cert_sent_to(key)) {
        crate::engine::protected::forget(gs, key);
    }
}

/// Forget what is live from `key` right now, sending them nothing: their typing, a call ringing
/// in or out or under way (its connection is closed, with no hangup sent)
/// from them waiting on us.
fn forget_live(gs: &mut GuiState, key: &str) {
    gs.chat.chat_typing_users.remove(key);
    if gs.calls.call_incoming.as_ref().is_some_and(|(k, _)| k == key) {
        gs.calls.call_incoming = None;
    }
    if gs.calls.call_outgoing.as_ref().is_some_and(|(k, _)| k == key) {
        gs.calls.call_outgoing = None;
        gs.calls.call_outgoing_deadline = None;
    }
    if gs.calls.call_active.as_ref().is_some_and(|(k, _)| k == key) {
        gs.calls.call_active = None;
        gs.calls.voice_connected_peers.remove(key);
        if let Some(ref webrtc) = gs.calls.webrtc {
            webrtc.close_peer(key.to_string());
        }
    }
}

// ── The list on every device ────────────────────────────────────────────────────────────────

/// `server` said what it holds of our list (`block_list`: at every sign-in, before it is asked for
/// any mail, and after every change). What our other devices blocked is taken back here at once, and
/// every server that holds less than this device now does is told.
pub(crate) fn on_held(gs: &mut GuiState, server: &str, frame: &serde_json::Value) {
    if !ensure_block_list(gs) {
        return;
    }
    let Some(list) = gs.chat.block_list.as_mut() else { return };
    let could_not = list.unread().contains(server);
    let before = list.dates();
    if list.heard(server, frame) {
        list.save();
        // Whoever's block is news was blocked on another device since, also one who is unblocked again.
        let after = list.dates();
        let here = people_here(gs);
        sweep(gs);
        for key in here {
            let id = id_of(&key);
            if after.get(&id) == before.get(&id) {
                continue;
            }
            forget_given(gs, &key);
            if is_blocked(gs, &key) {
                forget_live(gs, &key);
            }
        }
        crate::engine::dm::rebuild_dm_sidebar(gs);
    }
    if !could_not {
        say_unread(gs, server);
    }
    tell_servers(gs);
}

/// `server` has signed us in (its channel list, which comes after what it holds of our list). One that
/// said nothing of the list is told of: this device keeps the blocks it knows, and says that it may
/// lack others (never as if there were none).
pub(crate) fn on_signed_in(gs: &mut GuiState, server: &str) {
    if !ensure_block_list(gs) {
        return;
    }
    let Some(list) = gs.chat.block_list.as_mut() else { return };
    if !list.unread().contains(server) {
        list.signed_in(server);
        say_unread(gs, server);
    }
}

/// Say it when `server` could not give the list.
fn say_unread(gs: &mut GuiState, server: &str) {
    if gs.chat.block_list.as_ref().is_some_and(|l| l.unread().contains(server)) {
        gs.shell.pending_notices.push(unread_line(server));
    }
}

/// The line for a server that could not give the list (its notice, and Settings > Safety).
pub(crate) fn unread_line(server: &str) -> String {
    i18n::tf("safety.blocked_unread", &[("server", &crate::gui::pages::server_strip::host_of(server))])
}

/// The lines for Settings > Safety: the servers of mine that could not give the list (not one I have
/// removed since).
pub(crate) fn unread_lines(gs: &GuiState) -> Vec<String> {
    let mine = |server: &str| server == gs.active_server_key() || gs.chat.chat_servers.iter().any(|s| crate::gui::pages::chat::norm_server_url(&s.url) == server);
    gs.chat.block_list.iter().flat_map(|l| l.unread()).filter(|s| mine(s)).map(|s| unread_line(s)).collect()
}

/// Everyone [`forget_given`] or [`forget_live`] would change something for: the list names people by a
/// hash of their key, so a block that arrives is looked for among them.
fn people_here(gs: &GuiState) -> HashSet<String> {
    let mut out = gs.chat.dm_store.as_ref().map(DmStore::people).unwrap_or_default();
    out.extend(gs.chat.protected.setup.approved.iter().cloned());
    out.extend(gs.chat.chat_typing_users.keys().cloned());
    let calls = [&gs.calls.call_incoming, &gs.calls.call_outgoing, &gs.calls.call_active];
    out.extend(calls.into_iter().flatten().map(|(key, _)| key.clone()));
    out
}

/// Send our list to each connected server that holds less than it. One that has not said yet what
/// it holds is not sent anything: it says so as it signs us in, and `on_held` answers.
fn tell_servers(gs: &GuiState) {
    let Some(list) = gs.chat.block_list.as_ref() else { return };
    let tell = |client: &crate::net::ws_client::WsClient, server: &str| {
        if let Some(put) = list.owed(server).filter(|_| client.is_connected()) {
            client.send(&put.to_string());
        }
    };
    if let Some(client) = gs.chat.ws_client.as_ref() {
        tell(client, &gs.active_server_key());
    }
    for conn in gs.chat.connections.iter().filter(|c| c.identified) {
        if let Some(client) = conn.ws.as_ref() {
            tell(client, &conn.url);
        }
    }
}

// ── Notes to ourselves ──────────────────────────────────────────────────────────────────────

/// The `dm_put` of a note to ourselves (one ordinary signed sealed DM: from us, to us, sealed to
/// our own DM key, signed at `at`), and the note's id (`DmInner::dedupe_key`), which a caller can
/// remember as it sends so the echo is not applied again. None while the identity is locked. The
/// choice notes of 10n (engine/choice.rs), my tasks, events, folders and organisations travel so.
pub(crate) fn note_put_text(gs: &GuiState, text: &str, at: u64) -> Option<(serde_json::Value, String)> {
    let keys = gs.identity.identity_keys.as_ref()?;
    let me = &gs.profile.profile_public_key;
    let mine = keys.dm_keypair().ok()?;
    let inner = crate::net::dm_pq::build_signed_inner(keys, me, me, at, text).ok()?;
    let id = crate::net::dm_pq::parse_verify_inner(&inner).ok()?.dedupe_key();
    let sealed = crate::net::dm_pq::seal_v2(&mine.public_base64(), &inner).ok()?;
    Some((serde_json::json!({ "type": "dm_put", "to": me, "content": sealed }), id))
}

/// Send one `dm_put` to our own mailbox on every server we are connected to (the one we are on and
/// the parked ones), AT ONCE. Returns how many it went to. For a note that pairs with nothing and
/// keeps its own "not sent yet" mark until it has gone: a task note, the quiet hours' allow list.
/// Holding one back (BUG-259) would only open a window in which a crash loses it.
pub(crate) fn to_my_mailboxes(gs: &GuiState, text: &str) -> usize {
    to_my_mailboxes_as(gs, text, true)
}

/// [`to_my_mailboxes`] for a note that goes beside a message to someone else (a choice note, sent
/// with the pass to the person it is about): it waits a random while first, like my own copy of a
/// message (net/self_mail.rs, BUG-259), so it never lands beside that message on the relay.
pub(crate) fn to_my_mailboxes_after_a_while(gs: &GuiState, text: &str) -> usize {
    to_my_mailboxes_as(gs, text, false)
}

/// How many of my mailboxes a note sent now would reach: the main connection and every other
/// server connected and identified ([`to_my_mailboxes`] sends to exactly these). A sender checks it
/// before sealing, so a note is never sealed for nowhere (engine/synced_folders.rs).
pub(crate) fn my_mailboxes(gs: &GuiState) -> usize {
    let main = gs.chat.ws_client.as_ref().is_some_and(|c| c.is_connected()) as usize;
    main + gs.chat.connections.iter().filter(|c| c.identified && c.ws.as_ref().is_some_and(|w| w.is_connected())).count()
}

fn to_my_mailboxes_as(gs: &GuiState, text: &str, now: bool) -> usize {
    let send = |c: &crate::net::ws_client::WsClient| if now { c.send_now(text) } else { c.send(text) };
    let mut sent = 0;
    if let Some(client) = gs.chat.ws_client.as_ref().filter(|c| c.is_connected()) {
        send(client);
        sent += 1;
    }
    for conn in gs.chat.connections.iter().filter(|c| c.identified) {
        if let Some(ws) = conn.ws.as_ref().filter(|w| w.is_connected()) {
            send(ws);
            sent += 1;
        }
    }
    sent
}

/// Every native item of 10d's proof list that needs no socket. Each test was seen red once on
/// purpose, recorded at the test.
#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::net::household::{GivenPermit, GivenState};
    use humanity_core::build_permission::PermitMay;
    use humanity_protocol::pq_crypto::{derive_dilithium_seed, DilithiumKeypair};

    // The server these tests' apps are on, by the address passes and permits name (C8, 2026-11-21:
    // a pass names the address the app opened; the DM store's identity, `set_pass_server`, takes it
    // too, any text standing for the server's did:hum there).
    const SERVER: &str = "relay.example";

    /// The test identity as the app holds it: the key holder (src/net/keys.rs) and its public key.
    pub(crate) fn identity(n: u8) -> (crate::net::keys::IdentityKeys, String) {
        let (seed, key) = identity_bytes(n);
        (crate::net::keys::IdentityKeys::from_seed(&seed).expect("32 bytes"), key)
    }
    pub(crate) fn identity_bytes(n: u8) -> (Vec<u8>, String) {
        let seed = vec![n; 32];
        (seed.clone(), hex::encode(DilithiumKeypair::from_seed(&derive_dilithium_seed(&seed)).public_key()))
    }

    fn inner(from: &str, to: &str, ts: u64, text: &str) -> DmInner {
        DmInner { from: from.into(), to: to.into(), ts, text: text.into(), sig_b64: format!("{from}{to}{ts}{text}"), cert: None }
    }

    /// A signed-in app for `seed` / `me` on SERVER, with its own DM store and its own block list
    /// (unique files, the list in the temp directory).
    pub(crate) fn app(me: &str, keys: &crate::net::keys::IdentityKeys, tag: &str) -> GuiState {
        let mut gs = GuiState::default();
        gs.profile.profile_public_key = me.to_string();
        gs.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(keys.secret());
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
        let mut store = DmStore::load(keys, me, &format!("wss://{tag}-{nanos}.example"));
        store.set_pass_server(SERVER);
        gs.chat.dm_store = Some(store);
        gs.chat.block_list = Some(BlockList::in_temp(keys, me, tag));
        // This connection's mailbox has been read (10n N7), so the pass sweep runs.
        gs.chat.dm_fetch = crate::net::mailbox_fetch::MailboxFetch::already_read();
        gs
    }

    pub(crate) fn tidy(gs: &GuiState) {
        gs.chat.dm_store.as_ref().unwrap().remove_file_for_test();
        gs.chat.block_list.as_ref().unwrap().remove_file_for_test();
    }

    fn default_pass(serial: &str) -> SentPass {
        SentPass { serial: serial.into(), may: "give,invite,message,voice_message".into(), at: 0 }
    }

    /// WHOEVER IS BLOCKED IN THE WORLD IS BLOCKED IN CHAT, AND THE OTHER WAY ROUND, as soon as we may know who they are; until then by
    /// the server's code for them alone, which tells us nothing (docs/design/names-in-the-world.md).
    ///
    /// RED 2026-12-25 with each of: by the code alone though the key is known; what is done in one does not hold in the other; a block
    /// by pointing does not hold in chat; the code does not count.
    #[test]
    fn a_block_holds_in_chat_and_in_the_world() {
        let ((keys, me), (_, ben)) = (identity(143), identity(144));
        let mut gs = app(&me, &keys, "block-in-the-world");
        let nameless = Person { who: "0c".repeat(16), ..Default::default() };
        let known = Person { name: Some("Ben".into()), key: Some(ben.clone()), ..nameless.clone() };
        let mut world = hecs::World::new();
        let stands = |world: &mut hecs::World, person: &Person| {
            world.clear();
            let still = (glam::Vec3::ZERO, glam::Quat::IDENTITY);
            world.spawn((crate::net::sync::RemotePlayer { player_id: 7, person: person.clone(), is: None, look: None, last_position: still.0, target_position: still.0, last_rotation: still.1, target_rotation: still.1, velocity: still.0, interpolation_t: 1.0, last_update_time: 0.0, posture: Default::default(), doing: Default::default() },));
        };
        // He is Somebody when he is blocked by pointing at him; then he is a friend again, and shows his name.
        block_person(&mut gs, &nameless);
        assert!(is_blocked_person(&gs, &nameless) && is_blocked_person(&gs, &known) && !is_blocked(&gs, &ben));
        stands(&mut world, &nameless);
        who_is_who(&mut gs, &world);
        assert!(!is_blocked(&gs, &ben), "we do not know who he is");
        stands(&mut world, &known);
        who_is_who(&mut gs, &world);
        assert!(is_blocked(&gs, &ben), "in chat too");
        let listed = |gs: &GuiState| gs.chat.block_list.as_ref().unwrap().entries();
        let first = listed(&gs);
        assert_eq!(first.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["Ben"]);
        who_is_who(&mut gs, &world);
        assert_eq!(listed(&gs), first, "once");
        // Unblocked in chat, blocked in chat, unblocked in Safety, blocked by his card.
        unblock(&mut gs, &ben);
        who_is_who(&mut gs, &world);
        assert!(!is_blocked_person(&gs, &nameless) && !is_blocked_person(&gs, &known));
        block(&mut gs, &ben);
        assert!(!is_blocked_person(&gs, &nameless));
        who_is_who(&mut gs, &world);
        assert!(is_blocked_person(&gs, &nameless));
        let id = listed(&gs)[0].id.clone();
        unblock_listed(&mut gs, &id);
        assert!(!is_blocked_person(&gs, &known));
        block_person(&mut gs, &known);
        assert!(is_blocked(&gs, &ben) && is_blocked_person(&gs, &nameless));
        tidy(&gs);
    }

    /// Block withdraws every pass we gave and unfollows (10d, item 2), clears our "People I
    /// choose" ticks for them (10c-ii) and drops their request, with the one line and nothing
    /// addressed to them; their typing and their ring go too.
    /// Unblock gives nothing back.
    /// Seen red 2026-10-09 with `enforce_on_store`'s withdrawal line taken out: "every pass we
    /// gave is withdrawn" failed (both serials still standing). Seen red 2026-10-10 with
    /// `clear_ticks` taken out of `enforce_on_store`: "Block clears the choice" failed.
    #[test]
    fn block_withdraws_the_passes_and_unfollows() {
        let (seed, me) = identity(141);
        let (_b, ben) = identity(142);
        let mut gs = app(&me, &seed, "block-take-back");
        {
            let store = gs.chat.dm_store.as_mut().unwrap();
            store.record_pass_sent(&ben, default_pass(&"a1".repeat(16)));
            store.record_pass_sent(&ben, default_pass(&"a2".repeat(16)));
            store.set_following(&ben, true);
            store.set_follower(&ben, true);
            store.set_ticks(&ben, crate::net::reach::FriendTicks { message: false, call: true, give: true });
            store.add_request(crate::net::reach::ContactRequest { key: ben.clone(), ts: 1, pass: String::new() });
        }
        gs.chat.chat_typing_users.insert(ben.clone(), ("Ben".into(), std::time::Instant::now()));
        gs.calls.call_incoming = Some((ben.clone(), "Ben".into()));

        block(&mut gs, &ben);
        assert!(is_blocked(&gs, &ben));
        let store = gs.chat.dm_store.as_ref().unwrap();
        assert!(!store.cert_sent_to(&ben), "every pass we gave is withdrawn");
        assert_eq!(store.pending_withdrawals(), ["a1".repeat(16), "a2".repeat(16)], "and waits for the relay (cert_revoke for each serial)");
        assert!(!store.is_following(&ben), "we no longer follow them");
        assert!(!store.is_friend(&ben), "so they are no friend");
        assert_eq!(store.ticks(&ben), crate::net::reach::FriendTicks::default(), "Block clears the choice");
        assert!(store.requests().is_empty(), "their request is gone");
        assert!(gs.chat.chat_typing_users.is_empty() && gs.calls.call_incoming.is_none(), "their typing and their ring are forgotten");
        assert_eq!(gs.shell.pending_notices, [blocked_line().to_string()], "the one line");
        assert_eq!(gs.chat.block_list.as_ref().unwrap().entries().len(), 1);

        unblock(&mut gs, &ben);
        assert!(!is_blocked(&gs, &ben));
        let store = gs.chat.dm_store.as_ref().unwrap();
        assert!(!store.is_following(&ben) && !store.cert_sent_to(&ben), "unblock gives back neither the follow nor a pass");
        tidy(&gs);
    }

    /// A blocked key's DM is not stored or notified, and neither is anything else they send by
    /// DM: a follow notice, a pass, a contact request. Our own self-copy of a message to them is
    /// still ours. Through `ingest_dm` itself, which the dm_new arm's notification ding follows.
    /// Seen red 2026-10-09 with `screens_dm`'s call taken out of `ingest_dm`: "a blocked key's DM
    /// is not ingested" failed (ingest_dm returned true and stored the text).
    #[test]
    fn a_blocked_keys_dm_is_not_stored_or_notified() {
        let (seed, me) = identity(143);
        let (ben_seed, ben) = identity(144);
        let mut gs = app(&me, &seed, "block-dm");
        // Messages from anyone are let through here, so it is the block alone that stops Ben's.
        gs.chat.dm_store.as_mut().unwrap().set_reach_settings(crate::net::reach::ReachSettings {
            message: crate::net::reach::Audience::Anyone,
            ..Default::default()
        });
        assert!(crate::engine::dm::ingest_dm(&mut gs, &inner(&ben, &me, 1, "before")), "before the block, his DM is a DM");
        assert!(gs.chat.chat_dms.iter().any(|d| d.user_key == ben));
        block(&mut gs, &ben);
        gs.shell.pending_notices.clear();

        assert!(!crate::engine::dm::ingest_dm(&mut gs, &inner(&ben, &me, 2, "after")), "a blocked key's DM is not ingested");
        let store = gs.chat.dm_store.as_ref().unwrap();
        assert!(store.conversation(&ben).iter().all(|m| m.text != "after"), "and not stored");
        assert!(store.requests().is_empty(), "nor listed as a request");
        assert!(gs.shell.pending_notices.is_empty(), "and nothing is said");
        assert!(gs.chat.chat_dms.iter().all(|d| d.user_key != ben), "their conversation leaves the sidebar");

        assert!(!crate::engine::dm::ingest_dm(&mut gs, &inner(&ben, &me, 3, crate::net::dm_pq::CTL_FOLLOW)));
        assert!(!gs.chat.dm_store.as_ref().unwrap().is_follower(&ben), "a follow notice from them is dropped");
        let pass = humanity_protocol::pq_crypto::build_friend_cert(ben_seed.secret(), SERVER, &ben, &me, &"c1".repeat(16), &humanity_protocol::pq_crypto::FRIEND_PASS_DEFAULT_MAY).unwrap();
        let mut gift = inner(&ben, &me, 4, crate::net::dm_pq::CTL_FRIEND_CERT);
        gift.cert = Some(pass);
        crate::engine::dm::ingest_dm(&mut gs, &gift);
        assert_eq!(gs.chat.dm_store.as_ref().unwrap().cert_for(&ben), None, "a pass they send is not kept");
        assert!(crate::engine::dm::ingest_dm(&mut gs, &inner(&me, &ben, 5, "my own words")), "our own self-copy to them is still ours");
        tidy(&gs);
    }

    /// A blocked key's contact request is dropped: never listed, nothing said, its pass not
    /// kept. A refused DM from them is not listed either.
    /// Seen red 2026-10-09 with `screens_dm`'s blocked-key line returning false: "a blocked
    /// key's contact request is never listed" failed (one entry in Requests).
    #[test]
    fn a_blocked_keys_contact_request_is_dropped() {
        let (seed, me) = identity(145);
        let (ann_seed, ann) = identity(146);
        let mut gs = app(&me, &seed, "block-request");
        block(&mut gs, &ann);
        gs.shell.pending_notices.clear();
        let pass = humanity_protocol::pq_crypto::build_friend_cert(ann_seed.secret(), SERVER, &ann, &me, &"d1".repeat(16), &humanity_protocol::pq_crypto::FRIEND_PASS_DEFAULT_MAY).unwrap();
        let request = inner(&ann, &me, 7, &crate::net::reach::contact_request_text("Ann", &pass));
        assert!(!crate::engine::dm::ingest_dm(&mut gs, &request));
        assert!(gs.chat.dm_store.as_ref().unwrap().requests().is_empty(), "a blocked key's contact request is never listed");
        assert!(!crate::engine::dm::ingest_dm(&mut gs, &inner(&ann, &me, 8, "a stranger's words")));
        assert!(gs.chat.dm_store.as_ref().unwrap().requests().is_empty(), "nor is a DM their settings would have refused");
        assert!(gs.shell.pending_notices.is_empty(), "and nothing is said");
        tidy(&gs);
    }

    /// The pump's rule: a blocked key's channel post, typing, reaction, call ring (so no busy
    /// auto-reject is ever sent back) and direct-connection offer are dropped before the pump
    /// acts on them; anyone else's pass. A post already in the list is hidden by key in a
    /// channel, a group and a DM, and their reactions leave the counts.
    /// Seen red 2026-10-09 with `screens_out` matching only "chat": "a ring from a blocked key
    /// is dropped, so nothing is sent back" failed.
    #[test]
    fn a_blocked_keys_post_ring_and_offer_are_screened() {
        let (seed, me) = identity(147);
        let mut gs = app(&me, &seed, "block-pump");
        block(&mut gs, "cy");
        let frame = |kind: &str, from: &str| serde_json::json!({ "type": kind, "from": from, "action": "ring", "signal_type": "dc_offer" });
        assert!(screens_out(&gs, &frame("chat", "cy")), "a blocked key's channel post is dropped");
        assert!(screens_out(&gs, &frame("voice_call", "cy")), "a ring from a blocked key is dropped, so nothing is sent back");
        assert!(screens_out(&gs, &frame("webrtc_signal", "cy")), "an offer from them is never answered");
        assert!(screens_out(&gs, &frame("typing", "cy")) && screens_out(&gs, &frame("reaction", "cy")));
        assert!(!screens_out(&gs, &frame("voice_call", "dee")), "anyone else's ring goes on to the pump");
        assert!(!screens_out(&gs, &frame("members", "cy")), "the member list still lists them");
        assert!(!screens_out(&gs, &frame("chat", &me)), "our own posts are never screened");

        let post = |from: &str, channel: &str| crate::gui::ChatMessage { sender_key: from.into(), channel: channel.into(), ..Default::default() };
        for channel in ["global", "p2pgroup:g1", "dm:cy"] {
            assert!(hides_message(&gs, &post("cy", channel)), "a blocked key's post is hidden in {channel}");
            assert!(!hides_message(&gs, &post("dee", channel)));
        }
        assert!(!hides_message(&gs, &post(&me, "dm:cy")), "our own words to them stay");

        let mut reactions: HashMap<String, Vec<String>> = HashMap::new();
        reactions.insert("+1".into(), vec!["cy".into(), "dee".into()]);
        reactions.insert("fire".into(), vec!["cy".into()]);
        let shown = visible_reactions(&gs, &reactions);
        assert_eq!(shown.get("+1"), Some(&vec!["dee".to_string()]), "their reaction leaves the count");
        assert!(!shown.contains_key("fire"), "and an emoji only they used is gone");
        let none_blocked: HashMap<String, Vec<String>> = [("+1".to_string(), vec!["dee".to_string()])].into();
        assert!(matches!(visible_reactions(&gs, &none_blocked), Cow::Borrowed(_)), "nothing copied when nobody is blocked");

        tidy(&gs);
    }

    /// The `block_list` frame of a server that holds what `gs` would send it, over nothing.
    fn held(gs: &mut GuiState) -> serde_json::Value {
        let list = gs.chat.block_list.as_mut().unwrap();
        list.heard("a server", &serde_json::json!({ "data": null, "version": 0 }));
        serde_json::json!({ "type": "block_list", "data": list.owed("a server").expect("more than nothing")["data"], "version": 1 })
    }

    /// A BLOCK MADE ON ANOTHER DEVICE (BUG-437), heard from a server as it signs this one in: they
    /// are blocked here too, with that device's date, and what THIS device gave them is taken back
    /// at once, its passes, its follow, their request and their ring; a server that holds less is
    /// owed this device's own; Unblock there lifts it here; and nothing is ever shown as a message.
    #[test]
    fn a_block_made_on_another_device_takes_back_what_this_one_gave() {
        let (seed, me) = identity(148);
        let (_b, ben) = identity(149);
        let mut phone = app(&me, &seed, "block-phone");
        let mut desk = app(&me, &seed, "block-desk");
        {
            let store = desk.chat.dm_store.as_mut().unwrap();
            store.record_pass_sent(&ben, default_pass(&"e1".repeat(16)));
            store.set_following(&ben, true);
            store.add_request(crate::net::reach::ContactRequest { key: ben.clone(), ts: 1, pass: String::new() });
        }
        desk.calls.call_incoming = Some((ben.clone(), "Ben".into()));
        desk.chat.protected.setup.approved.push(ben.clone());
        block(&mut desk, "dee");

        block(&mut phone, &ben);
        on_held(&mut desk, "a server", &held(&mut phone));
        assert!(is_blocked(&desk, &ben), "our other device blocks him too");
        let at = |gs: &GuiState| gs.chat.block_list.as_ref().unwrap().blocked_at(&ben);
        assert_eq!(at(&desk), at(&phone), "with the date of the block");
        let store = desk.chat.dm_store.as_ref().unwrap();
        assert!(!store.cert_sent_to(&ben) && store.pending_withdrawals() == ["e1".repeat(16)], "its pass is taken back");
        assert!(!store.is_following(&ben) && store.requests().is_empty() && desk.calls.call_incoming.is_none(), "and the rest");
        assert!(!desk.chat.protected.setup.approved.contains(&ben), "befriending him again needs the PIN");
        assert!(desk.chat.block_list.as_ref().unwrap().owed("a server").is_some(), "the server is owed Dee");

        unblock(&mut phone, &ben);
        on_held(&mut desk, "a server", &held(&mut phone));
        assert!(!is_blocked(&desk, &ben) && is_blocked(&desk, "dee"), "Unblock there lifts it here, and only that");
        assert!(!desk.chat.dm_store.as_ref().unwrap().is_following(&ben), "giving nothing back");
        tidy(&phone);
        tidy(&desk);
    }

    /// BLOCKED AND UNBLOCKED WHILE THIS DEVICE WAS OFF: it hears only of the Unblock, and takes back
    /// what it gave before all the same (his pass, his building permit, the follow), on the server it is
    /// on and on any other as that one's store is next opened; what is given after that stays.
    #[test]
    fn a_block_lifted_before_this_device_heard_of_it_still_takes_back() {
        let (seed, me) = identity(151);
        let (_b, ben) = identity(152);
        let mut phone = app(&me, &seed, "missed-phone");
        let mut desk = app(&me, &seed, "missed-desk");
        let give = |gs: &mut GuiState, serial: &str| {
            let at = date_for(gs, &ben);
            let store = gs.chat.dm_store.as_mut().unwrap();
            store.record_pass_sent(&ben, SentPass { at, ..default_pass(&serial.repeat(16)) });
            store.follow(&ben, at);
        };
        let given = |gs: &GuiState| {
            let store = gs.chat.dm_store.as_ref().unwrap();
            (store.cert_sent_to(&ben), store.is_following(&ben))
        };
        give(&mut desk, "e2");
        let (now, plot) = (now_ms(), "r0-30-0".to_string());
        let permit = GivenPermit { to: ben.clone(), plot, may: PermitMay::Build, serial: "e4".repeat(16), expiry: now / 1000 + 600_000, at: now, state: GivenState::Taken };
        desk.chat.dm_store.as_mut().unwrap().record_given(permit, now / 1000);
        block(&mut phone, &ben);
        unblock(&mut phone, &ben);
        on_held(&mut desk, "a server", &held(&mut phone));
        assert!(!is_blocked(&desk, &ben));
        assert_eq!(given(&desk), (false, false), "what it gave before the block is taken back");
        assert_eq!(desk.chat.dm_store.as_ref().unwrap().permits_given()[0].state, GivenState::TakenBack, "his building permit too");

        give(&mut desk, "e3");
        crate::engine::dm::sweep_friend_passes(&mut desk);
        on_held(&mut desk, "a server", &held(&mut phone));
        assert_eq!(given(&desk), (true, true), "friends again: that stays");

        // Another server of mine: its store acts on the block as it is opened.
        let there = "https://missed.example";
        let mut other = DmStore::load(&seed, &me, there);
        other.follow(&ben, now);
        other.save();
        let here = desk.chat.dm_store.take();
        desk.servers.server_url = there.into();
        assert!(crate::engine::dm::ensure_dm_store(&mut desk));
        assert_eq!(given(&desk), (false, false), "what was given there before is taken back too");
        give(&mut desk, "e5");
        sweep(&mut desk);
        assert_eq!(given(&desk), (true, true), "and what is given there since stays");
        desk.chat.dm_store.as_ref().unwrap().remove_file_for_test();
        desk.chat.dm_store = here;
        tidy(&phone);
        tidy(&desk);
    }

    /// HEARD LATE, IT TAKES BACK ONLY WHAT IS OLDER (the third review, 2026-12-24). Blocked and unblocked on
    /// my phone while that had no connection; then I befriend Ben again on the desk, which has not heard:
    /// when the phone's list comes, what I gave him since stays, and only what is from before the block
    /// goes. The same when the desk's own list is lost and it hears the old block as if it were news.
    #[test]
    fn what_was_given_since_an_unblock_stays_when_the_block_is_heard_late() {
        let (seed, me) = identity(157);
        let (_b, ben) = identity(158);
        let mut phone = app(&me, &seed, "late-phone");
        let mut desk = app(&me, &seed, "late-desk");
        block(&mut phone, &ben);
        unblock(&mut phone, &ben);
        let since = date_for(&phone, &ben) + 1;
        let permit = |serial: &str, at: u64| GivenPermit { to: ben.clone(), plot: "r0-30-0".into(), may: PermitMay::Build, serial: serial.repeat(16), expiry: since / 1000 + 600_000, at, state: GivenState::Taken };
        let store = desk.chat.dm_store.as_mut().unwrap();
        store.follow(&ben, since);
        store.record_pass_sent(&ben, SentPass { serial: "c1".repeat(16), may: "give".into(), at: since });
        store.choose(&ben, "give", since);
        store.queue_choice(&ben, "give", since);
        store.record_given(permit("c2", 1), since / 1000);
        store.record_given(permit("c3", since), since / 1000);
        desk.chat.protected.setup.approved.push(ben.clone());
        for serial in ["c2", "c3"] {
            desk.homes.household.on_their_way.push(crate::net::household::PermitPut {
                reference: serial.into(),
                peer: ben.clone(),
                plot: "r0-30-0".into(),
                serial: serial.repeat(16),
                expiry: since / 1000 + 600_000,
                days: 7,
                self_copy: serde_json::Value::Null,
                at: std::time::Instant::now(),
            });
        }
        let stands = |gs: &GuiState, when: &str| {
            let store = gs.chat.dm_store.as_ref().unwrap();
            assert!(store.is_following(&ben) && store.cert_sent_to(&ben), "{when}: still a friend");
            assert_eq!(store.choice(&ben).map(|c| c.may.as_str()), Some("give"), "{when}: what he may do");
            assert_eq!(store.pending_choices().len(), 1, "{when}: which my other devices still hear of");
            let permits: Vec<_> = store.permits_given().iter().map(|p| (&p.serial[..2], p.state.may_stand())).collect();
            assert_eq!(permits, [("c2", false), ("c3", true)], "{when}: only the permit from before the block goes");
            let waiting: Vec<_> = gs.homes.household.on_their_way.iter().map(|p| p.reference.as_str()).collect();
            assert_eq!(waiting, ["c3"], "{when}: and only its answer is no longer waited for");
            assert_eq!(store.pending_withdrawals(), ["c2".repeat(16)], "{when}: and nothing else is withdrawn");
            assert_eq!(gs.chat.protected.setup.approved, [ben.clone()], "{when}: no PIN is asked again");
        };
        on_held(&mut desk, "a server", &held(&mut phone));
        assert!(!is_blocked(&desk, &ben));
        stands(&desk, "heard late");

        desk.chat.block_list.as_ref().unwrap().remove_file_for_test();
        desk.chat.block_list = Some(BlockList::in_temp(&seed, &me, "late-desk-again"));
        sweep(&mut desk);
        on_held(&mut desk, "a server", &held(&mut phone));
        stands(&desk, "heard again after the desk's list was lost");

        // A block that stands takes all of it, whatever its date: a clock here may run ahead.
        let ahead = since + 3_600_000;
        let store = desk.chat.dm_store.as_mut().unwrap();
        store.follow(&ben, ahead);
        store.choose(&ben, "give", ahead);
        store.queue_choice(&ben, "give", ahead);
        store.record_given(permit("c4", ahead), since / 1000);
        block(&mut phone, &ben);
        on_held(&mut desk, "a server", &held(&mut phone));
        let store = desk.chat.dm_store.as_ref().unwrap();
        assert!(!store.is_following(&ben) && !store.cert_sent_to(&ben) && store.permits_given().iter().all(|p| !p.state.may_stand()));
        assert!(store.pending_choices().is_empty() && store.choice(&ben).is_some_and(|c| c.may.is_empty()));
        assert!(desk.chat.protected.setup.approved.is_empty() && desk.homes.household.on_their_way.is_empty());
        tidy(&phone);
        tidy(&desk);
    }

    /// EACH PASS GOES BY ITS OWN DATE (the fourth review, 2026-12-24). Blocked and unblocked on my phone;
    /// the desk hears late. Eve's pass is from after the Unblock, and the desk never heard of the follow
    /// it came with: it stays, also when it is still waiting for its answer. Fay is a friend again since,
    /// but holds a pass from before as well: that one goes. Gus's was renewed since by a device that had
    /// not heard, with the Call I had once ticked for him: the tick goes, and so does the pass.
    #[test]
    fn a_pass_goes_by_its_own_date() {
        let (seed, me) = identity(162);
        let mut phone = app(&me, &seed, "own-date-phone");
        let mut desk = app(&me, &seed, "own-date-desk");
        for key in ["eve", "fay", "gus"] {
            block(&mut phone, key);
            unblock(&mut phone, key);
        }
        let since = now_ms() + 60_000;
        let pass = |serial: &str, at: u64| SentPass { at, ..default_pass(serial) };
        let on_its_way = |serial: &str| crate::net::put_answers::PendingPut {
            reference: serial.into(),
            peer: "eve".into(),
            pass: pass(serial, since),
            self_copy: serde_json::Value::Null,
            held: crate::net::put_answers::Held::Request,
            at: std::time::Instant::now(),
        };
        desk.chat.protected.setup.approved = vec!["eve".into(), "gus".into()];
        let store = desk.chat.dm_store.as_mut().unwrap();
        store.record_pass_sent("eve", pass("e1", since));
        store.pass_on_its_way("eve", pass("e2", since));
        store.pass_on_its_way("eve", pass("e3", 1));
        store.follow("fay", since);
        store.record_pass_sent("fay", pass("f1", 1));
        store.record_pass_sent("fay", pass("f2", since));
        store.choose("gus", "call,message", 2);
        store.record_pass_sent("gus", SentPass { serial: "a1".into(), may: "call,message".into(), at: since });
        for serial in ["e2", "e3"] {
            desk.chat.pending_puts.hold(on_its_way(serial));
        }
        on_held(&mut desk, "a server", &held(&mut phone));
        sweep(&mut desk);
        let store = desk.chat.dm_store.as_ref().unwrap();
        let standing = |key: &str| store.passes_sent_to(key).iter().map(|p| p.serial.as_str()).collect::<Vec<_>>();
        assert_eq!(standing("eve"), ["e1"], "given since: it stays, though nothing here says I follow her");
        assert_eq!(desk.chat.pending_puts.serials_to("eve"), ["e2"], "and of those waiting, only the older is given up");
        assert!(store.is_following("fay") && standing("fay") == ["f2"], "a friend again, without the pass from before");
        assert!(standing("gus").is_empty(), "no pass allows more than what is left ticked");
        let mut gone = store.pending_withdrawals().to_vec();
        gone.sort();
        assert_eq!(gone, ["a1", "e3", "f1"]);
        assert_eq!(desk.chat.protected.setup.approved, ["eve"], "the PIN is asked again only for him who holds nothing");
        tidy(&phone);
        tidy(&desk);
    }

    /// A block made on my phone withdraws a pass, and the server's word of that reaches the desk before the
    /// list does, which marks her pass "changed on my other device" (10m R3). The block says why: the mark
    /// goes with it, or the desk would never give her a pass once we are friends again.
    #[test]
    fn a_block_ends_the_mark_its_withdrawal_left() {
        let (seed, me) = identity(164);
        let mut phone = app(&me, &seed, "mark-phone");
        let mut desk = app(&me, &seed, "mark-desk");
        let store = desk.chat.dm_store.as_mut().unwrap();
        store.follow("eve", 1000);
        store.record_pass_sent("eve", default_pass("e1"));
        block(&mut phone, "eve");
        crate::engine::dm::withdrawal_confirmed(&mut desk, &serde_json::json!({ "type": "cert_revoked", "serial": default_pass("e1").serial }));
        assert!(desk.chat.dm_store.as_ref().unwrap().changed_elsewhere("eve"), "marked, not having heard why");
        on_held(&mut desk, "a server", &held(&mut phone));
        let store = desk.chat.dm_store.as_ref().unwrap();
        assert!(!store.changed_elsewhere("eve") && !store.is_following("eve"));
        tidy(&phone);
        tidy(&desk);
    }

    /// The date of a block counts what a server I am parked on knows, not only the one I am on.
    #[test]
    fn a_block_is_dated_after_what_was_given_on_another_server() {
        let (seed, me) = identity(165);
        let mut gs = app(&me, &seed, "parked-given");
        let url = crate::gui::pages::chat::norm_server_url(&format!("https://parked-given-{}-{}.example", std::process::id(), now_ms()));
        gs.chat.connections.push(crate::gui::ServerConnection { url: url.clone(), display_url: url.clone(), ..Default::default() });
        let ahead = now_ms() + 3_600_000;
        let mut parked = DmStore::load(&seed, &me, &url);
        parked.follow("eve", ahead);
        parked.record_pass_sent("eve", SentPass { at: ahead, ..default_pass("e1") });
        parked.save();
        block(&mut gs, "eve");
        unblock(&mut gs, "eve");
        let mut parked = DmStore::load(&seed, &me, &url);
        assert!(catch_up(&gs, &mut parked));
        assert!(!parked.is_following("eve") && !parked.cert_sent_to("eve"), "taken back there too as that store is next opened");
        parked.remove_file_for_test();
        tidy(&gs);
    }

    /// A block is dated after everything given before it, though a device whose clock runs ahead gave it:
    /// one of mine that hears of the block and of the Unblock together still takes that back.
    #[test]
    fn a_block_is_dated_after_what_was_given() {
        let (seed, me) = identity(163);
        let ahead = now_ms() + 3_600_000;
        let mut phone = app(&me, &seed, "ahead-phone");
        let mut desk = app(&me, &seed, "ahead-desk");
        let permit = GivenPermit { to: "hal".into(), plot: "r0-30-0".into(), may: PermitMay::ComeIn, serial: "b1".repeat(16), expiry: ahead / 1000, at: ahead, state: GivenState::Taken };
        for gs in [&mut phone, &mut desk] {
            let store = gs.chat.dm_store.as_mut().unwrap();
            store.follow("eve", ahead);
            store.record_pass_sent("fay", SentPass { at: ahead, ..default_pass("f1") });
            store.pass_on_its_way("gus", SentPass { at: ahead, ..default_pass("a1") });
            store.record_given(permit.clone(), now_ms() / 1000);
            store.choose("ida", "give", ahead);
        }
        for key in ["eve", "fay", "gus", "hal", "ida"] {
            block(&mut phone, key);
            unblock(&mut phone, key);
        }
        on_held(&mut desk, "a server", &held(&mut phone));
        let store = desk.chat.dm_store.as_ref().unwrap();
        assert!(!store.is_following("eve") && !store.cert_sent_to("fay") && store.passes_unanswered_to("gus").is_empty());
        assert!(!store.permits_given()[0].state.may_stand() && store.choice("ida").is_some_and(|c| c.may.is_empty()));
        tidy(&phone);
        tidy(&desk);
    }

    /// A pass another device of mine renewed by itself, not having heard of the block either, is no new
    /// friendship: what I gave him before the block goes, that pass with it.
    #[test]
    fn a_pass_renewed_by_itself_makes_no_new_friendship() {
        let (seed, me) = identity(159);
        let ((_c, cal), (_d, dot)) = (identity(160), identity(161));
        let mut phone = app(&me, &seed, "renewed-phone");
        let mut desk = app(&me, &seed, "renewed-desk");
        block(&mut phone, &cal);
        unblock(&mut phone, &cal);
        let since = date_for(&phone, &cal) + 1;
        // My follow of Cal and my request to Dot, from before, are read only now, but count from when
        // they were made.
        crate::engine::dm::ingest_dm(&mut desk, &inner(&me, &cal, 5, crate::net::dm_pq::CTL_FOLLOW));
        let to_dot = humanity_protocol::pq_crypto::build_friend_cert(seed.secret(), SERVER, &me, &dot, &"d2".repeat(16), &humanity_protocol::pq_crypto::FRIEND_PASS_DEFAULT_MAY).unwrap();
        crate::engine::dm::ingest_dm(&mut desk, &inner(&me, &dot, 6, &crate::net::reach::contact_request_text("Me", &to_dot)));
        let store = desk.chat.dm_store.as_ref().unwrap();
        assert_eq!((store.befriended_at(&cal), store.befriended_at(&dot)), (5, 6));
        let mut echo = inner(&me, &cal, since, crate::net::dm_pq::CTL_FRIEND_CERT);
        echo.cert = Some(humanity_protocol::pq_crypto::build_friend_cert(seed.secret(), SERVER, &me, &cal, &"d1".repeat(16), &humanity_protocol::pq_crypto::FRIEND_PASS_DEFAULT_MAY).unwrap());
        crate::engine::dm::ingest_dm(&mut desk, &echo);
        assert!(desk.chat.dm_store.as_ref().unwrap().cert_sent_to(&cal), "the renewed pass is on the desk's record");
        on_held(&mut desk, "a server", &held(&mut phone));
        let store = desk.chat.dm_store.as_ref().unwrap();
        assert!(!store.is_following(&cal) && !store.cert_sent_to(&cal), "the friendship from before the block goes");
        assert_eq!(store.pending_withdrawals(), ["d1".repeat(16)]);
        tidy(&phone);
        tidy(&desk);
    }

    /// A LIST THAT CANNOT BE READ IS SAID, NEVER TAKEN FOR AN EMPTY ONE: a server that fails to read
    /// it, one whose copy does not open, and one that signs us in without a word. The blocks this
    /// device knows stay, it is said once while it lasts, and a copy that opens ends it.
    #[test]
    fn a_list_that_cannot_be_read_is_said_and_changes_nothing() {
        let (seed, me) = identity(153);
        let mut gs = app(&me, &seed, "unread");
        block(&mut gs, "dee");
        let good = held(&mut gs);
        let said = |gs: &mut GuiState| std::mem::take(&mut gs.shell.pending_notices);
        said(&mut gs);
        let line = [unread_line("https://a.example")];
        assert!(line[0].contains("a.example"), "it names the server: {line:?}");
        for frame in [serde_json::json!({ "failed": true }), serde_json::json!({ "data": "AAAA", "version": 3 })] {
            on_held(&mut gs, "https://a.example", &frame);
            on_held(&mut gs, "https://a.example", &frame);
            on_signed_in(&mut gs, "https://a.example");
            assert_eq!(said(&mut gs), line, "said once: {frame}");
            assert!(is_blocked(&gs, "dee"));
            on_held(&mut gs, "https://a.example", &good);
            assert!(gs.chat.block_list.as_ref().unwrap().unread().is_empty(), "a copy that opens ends it");
        }
        on_signed_in(&mut gs, "https://a.example");
        assert_eq!(said(&mut gs), [""; 0], "nothing to say of a server that gave it");
        on_signed_in(&mut gs, "https://b.example");
        assert_eq!(said(&mut gs), [unread_line("https://b.example")], "one that says nothing at all");
        assert!(unread_lines(&gs).is_empty(), "Settings does not go on about a server that is not mine any more");
        gs.servers.server_url = "https://b.example/".into();
        assert_eq!(unread_lines(&gs), [unread_line("https://b.example")]);
        tidy(&gs);
    }

    /// A server's bot is no person: it cannot be blocked, so it never comes onto the list.
    #[test]
    fn a_bot_cannot_be_blocked() {
        let (seed, me) = identity(154);
        let mut gs = app(&me, &seed, "bot");
        block(&mut gs, "bot_deploy_bot");
        assert!(gs.chat.block_list.as_ref().unwrap().is_empty() && !blockable(&gs, "bot_deploy_bot") && !blockable(&gs, &me));
        assert!(blockable(&gs, "dee"));
        tidy(&gs);
    }

    /// A block made elsewhere reaches this server's store on its next member list: the sweep
    /// takes back the pass and the follow there too.
    /// Seen red 2026-10-09 with `sweep`'s loop body taken out: "the sweep takes back a pass
    /// given on this server" failed.
    #[test]
    fn the_sweep_takes_back_what_a_block_made_elsewhere_could_not() {
        let (seed, me) = identity(150);
        let mut gs = app(&me, &seed, "block-sweep");
        gs.chat.block_list.as_mut().unwrap().block("fay", "Fay", 10);
        gs.chat.dm_store.as_mut().unwrap().record_pass_sent("fay", default_pass(&"f1".repeat(16)));
        gs.chat.dm_store.as_mut().unwrap().set_following("fay", true);
        crate::engine::dm::sweep_friend_passes(&mut gs);
        let store = gs.chat.dm_store.as_ref().unwrap();
        assert!(!store.cert_sent_to("fay"), "the sweep takes back a pass given on this server");
        assert!(!store.is_following("fay"));
        tidy(&gs);
    }

    /// The echo of our own pass or follow for someone we have since blocked, sent by a device
    /// that had not heard of the block yet, does not bring them back: the block wins, the pass is
    /// withdrawn again and the follow is not kept.
    /// Seen red 2026-10-09 with the own-echo branch taken out of `screens_dm`: "a pass our other
    /// device gave them is withdrawn again" failed.
    #[test]
    fn an_echo_of_our_own_pass_for_someone_blocked_does_not_bring_it_back() {
        use crate::net::dm_pq::{CTL_FOLLOW, CTL_FRIEND_CERT};
        let (seed, me) = identity(151);
        let (_g, gus) = identity(152);
        let mut gs = app(&me, &seed, "block-echo");
        block(&mut gs, &gus);
        let pass = humanity_protocol::pq_crypto::build_friend_cert(seed.secret(), SERVER, &me, &gus, &"a7".repeat(16), &humanity_protocol::pq_crypto::FRIEND_PASS_DEFAULT_MAY).unwrap();
        let mut echo = inner(&me, &gus, 20, CTL_FRIEND_CERT);
        echo.cert = Some(pass);
        assert!(!crate::engine::dm::ingest_dm(&mut gs, &echo));
        let store = gs.chat.dm_store.as_ref().unwrap();
        assert!(!store.cert_sent_to(&gus), "a pass our other device gave them is withdrawn again");
        assert!(store.pending_withdrawals().contains(&"a7".repeat(16)), "its serial goes to the relay");
        crate::engine::dm::ingest_dm(&mut gs, &inner(&me, &gus, 21, CTL_FOLLOW));
        assert!(!gs.chat.dm_store.as_ref().unwrap().is_following(&gus), "nor does our follow come back");
        assert!(is_blocked(&gs, &gus), "the block wins");
        tidy(&gs);
    }

    /// UNBLOCKING GIVES NOTHING BACK, on a device set up later too: it reads our old follow, pass and
    /// choice in the mailbox, from before the block, and takes up none of them; the ones from after the
    /// Unblock count.
    #[test]
    fn a_later_device_takes_up_nothing_from_before_a_block() {
        use crate::net::dm_pq::{CTL_FOLLOW, CTL_FRIEND_CERT};
        let (seed, me) = identity(155);
        let (_h, hal) = identity(156);
        let mut phone = app(&me, &seed, "before-phone");
        let mut new = app(&me, &seed, "before-new");
        block(&mut phone, &hal);
        unblock(&mut phone, &hal);
        on_held(&mut new, "a server", &held(&mut phone));
        let blocked = phone.chat.block_list.as_ref().unwrap().dates()[&id_of(&hal)];
        let mail = |gs: &mut GuiState, ts: u64, serial: &str, asked: &str| {
            let pass = |serial: &str| humanity_protocol::pq_crypto::build_friend_cert(seed.secret(), SERVER, &me, &hal, &serial.repeat(16), &humanity_protocol::pq_crypto::FRIEND_PASS_DEFAULT_MAY).unwrap();
            let mut echo = inner(&me, &hal, ts, CTL_FRIEND_CERT);
            echo.cert = Some(pass(serial));
            crate::engine::dm::ingest_dm(gs, &inner(&me, &hal, ts, CTL_FOLLOW));
            crate::engine::dm::ingest_dm(gs, &echo);
            crate::engine::dm::ingest_dm(gs, &inner(&me, &hal, ts, &crate::net::reach::contact_request_text("Me", &pass(asked))));
            let store = gs.chat.dm_store.as_ref().unwrap();
            (store.is_following(&hal), store.cert_sent_to(&hal))
        };
        assert_eq!(mail(&mut new, blocked - 1, "b7", "b9"), (false, false), "the follow, the pass and the contact request from before");
        assert_eq!(new.chat.dm_store.as_ref().unwrap().pending_withdrawals(), ["b7".repeat(16), "b9".repeat(16)], "whose passes are withdrawn: the device that gave them may be gone");
        assert!(blocked_since(&new, &hal, blocked) && !blocked_since(&new, &hal, blocked + 1), "a choice note and a building permit are asked the same");
        assert_eq!(mail(&mut new, blocked + 1, "b8", "ba"), (true, true), "friends again");
        tidy(&phone);
        tidy(&new);
    }
}
