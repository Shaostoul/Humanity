//! "Who can reach me" (step B of docs/design/blocking-and-safe-mode.md, section 10c), the
//! native client's half that touches the socket and the app state: the relay's `reach_settings`
//! (the only source of what Settings > Safety shows) and `reach_refused`, the `reach_set` the
//! page sends, contact requests sent and received, the Requests list's Accept and Ignore, and
//! the "People I choose" ticks (Message, Call and Give per friend, 10c-ii), which re-issue a
//! friend's pass (engine/dm.rs `follow_choice`). The rules themselves, without a socket, are
//! src/net/reach.rs.
//!
//! A contact request (10c, amended in review) is an ordinary signed sealed DM whose text is
//! `[[hum:contact-request:v1]]{"name":...,"pass":...}`, sent with `"contact_request": true` so the
//! relay lets it past the recipient's gate. The pass is the requester's for the recipient: Accept
//! stores it and attaches it to the reply, which is how the reply gets past the REQUESTER's own
//! gate, so two people on the safe defaults can become friends.
//!
//! The message pump (frame_ws_poll.rs) reaches this file through one line, `on_frame`; it sits
//! at its file-size budget, so nothing more goes there.

use humanity_core::i18n;
use crate::gui::GuiState;
use crate::net::dm_pq::DmInner;
use crate::net::dm_store::{DmStore, SentPass};
use crate::net::reach::{Audience, ContactRequest, ReachKind, ReachSettings};

/// How long Settings > Safety waits for the server to answer a change before saying it has not.
pub(crate) const REACH_ANSWER_WAIT: std::time::Duration = std::time::Duration::from_secs(10);

/// The relay's step B frames, from the message pump: `reach_settings` and `reach_refused`.
pub(crate) fn on_frame(gs: &mut GuiState, frame: &serde_json::Value) {
    match frame.get("type").and_then(|t| t.as_str()) {
        Some("reach_settings") => on_reach_settings(gs, frame),
        Some("reach_refused") => on_reach_refused(gs, frame),
        _ => {}
    }
}

/// `reach_settings`: what the server holds for us, after every sign-in and every `reach_set`.
/// Kept in the DM store (per server, encrypted), which is where the Safety page and the "show
/// as a request" rule read it.
fn on_reach_settings(gs: &mut GuiState, frame: &serde_json::Value) {
    let Some(settings) = ReachSettings::from_frame(frame) else {
        log::warn!("reach_settings not read (a kind missing or a word this app does not know): {frame}");
        return;
    };
    gs.chat.reach.asked = None;
    gs.chat.reach.status.clear();
    if crate::engine::dm::ensure_dm_store(gs) {
        if let Some(store) = gs.chat.dm_store.as_mut() {
            store.set_reach_settings(settings);
            store.save();
        }
    }
}

/// `reach_refused`: the person's gate turned away something we sent. A message: their
/// conversation (and their profile card) shows the notice, and when the person's own Follow or
/// message was what they turned away, the contact request goes by itself (`ask_by_itself`,
/// 2026-12-20). A call is never
/// answered at all (10c), so nothing arrives for one.
fn on_reach_refused(gs: &mut GuiState, frame: &serde_json::Value) {
    let Some(to) = frame.get("to").and_then(|v| v.as_str()).filter(|t| !t.is_empty()) else { return };
    // The play journal's net kind: what kind of reach was refused, never who (the never-in-it list).
    let kind = frame.get("kind").and_then(|v| v.as_str()).unwrap_or("");
    humanity_core::play_journal::record("net", &format!("Refused by the other person's choices: {kind}"), serde_json::json!({ "kind": kind, "server": gs.servers.server_url }));
    match frame.get("kind").and_then(|v| v.as_str()).and_then(ReachKind::from_wire) {
        // Not a notice of its own: our own control messages (a follow, a pass) are refused the
        // same way, and a notice for each would read as an error the person never made. The
        // conversation shows it where a message was written.
        Some(ReachKind::Message) => {
            // A report to a group's creator that their server did not let through (10j) is said
            // as such, never answered with a contact request. A refused contact request (only
            // "Nobody" refuses one) says they are not taking requests, and none goes to them
            // again; a refused message sends one by itself when it was the person's own doing.
            if crate::engine::group_report::refused(gs, to) {
            } else if frame.get("request").and_then(|v| v.as_bool()) == Some(true) {
                gs.chat.reach.refused.insert(to.to_string(), crate::net::reach::Refusal::NotTakingRequests);
                gs.chat.reach.wants_request.remove(to);
            } else {
                let at = gs.chat.reach.refused.entry(to.to_string()).or_insert(crate::net::reach::Refusal::Refused);
                // A refused text after a refused voice message: a contact request may go now.
                if *at == crate::net::reach::Refusal::VoiceRefused {
                    *at = crate::net::reach::Refusal::Refused;
                }
                // A message the person wrote to them is on its way (the outbox's, waiting for its
                // answer, which comes right after this): this refusal is that message's.
                if gs.chat.chat_outbox.went.iter().any(|(_, peer, _)| peer == to) {
                    wants_request(gs, to);
                }
                ask_by_itself(gs, to);
            }
        }
        // A refused voice message (2026-12-08): its own notice in their conversation, with no offer
        // of a contact request (they may well take our texts) and the way that does work: typing.
        Some(ReachKind::VoiceMessage) => {
            gs.chat.reach.refused.insert(to.to_string(), crate::net::reach::Refusal::VoiceRefused);
        }
        _ => {}
    }
}

/// Ask the server to set one kind's audience (`reach_set`). The page keeps showing what the
/// server last said until its `reach_settings` answer arrives.
pub(crate) fn ask(gs: &mut GuiState, kind: ReachKind, audience: Audience) {
    // Step G: while the protected setup is on, changing a row needs the PIN.
    if !crate::engine::protected::allows(gs, crate::net::protected::ProtectedAction::ReachRow(kind, audience)) {
        return;
    }
    let Some(client) = gs.chat.ws_client.as_ref().filter(|c| c.is_connected()) else {
        gs.chat.reach.status = i18n::t("chat.safety.reach_offline").to_string();
        return;
    };
    client.send(&ReachSettings::reach_set_frame(&[(kind, audience)]).to_string());
    let mut want = current(gs).unwrap_or_default();
    want.set(kind, audience);
    gs.chat.reach.asked = Some((want, std::time::Instant::now()));
    gs.chat.reach.status.clear();
}

/// What the server last said, if it has said (nothing while not signed in to one).
pub(crate) fn current(gs: &GuiState) -> Option<ReachSettings> {
    gs.chat.dm_store.as_ref().and_then(|s| s.reach_settings())
}

/// Do we share a P2P group with `key`? The groups the relay lists for us and the open group's
/// roster (the same facts the direct-connection gate reads, frame_ws_poll_offers.rs). Before the
/// group list has loaded the answer is not known here, and then the relay's own check stands
/// (true). Only for tidying the Requests list (`settle_requests`): the checks on what ARRIVES (a
/// DM's text, a call's ring) take the server's word instead (`LET_THROUGH_SHARES_GROUP`).
pub(crate) fn shares_group(gs: &GuiState, key: &str) -> bool {
    gs.chat.p2p_groups_last_fetch.is_none()
        || gs.chat.p2p_groups.iter().any(|g| g.members.iter().any(|m| m == key))
        || gs.chat.p2p_group_fp_to_key.values().any(|k| k == key)
}

// ── Arrival ─────────────────────────────────────────────────────────────────

/// Group membership in this app's own checks on what arrives is the SERVER's call (10m R8): under
/// "Friends and people in my groups", someone the server let a DM or a ring through from counts as
/// sharing a group with us, because the relay checked group membership against its own records
/// before passing it on. This app's own list of groups goes stale (the desktop refreshes it only
/// while Chat is open), and an allowed ring from someone who had just joined a group was dropped.
/// It only matters under that audience; every other one ignores it.
pub(crate) const LET_THROUGH_SHARES_GROUP: bool = true;

/// THE "show as a request" rule on arrival (10c): a verified DM from someone our own message
/// setting would refuse goes to the Requests list, name only, and its text is dropped here,
/// never stored. Returns true when it was screened out (the caller renders nothing).
pub(crate) fn file_if_refused(gs: &mut GuiState, inner: &DmInner) -> bool {
    let Some(store) = gs.chat.dm_store.as_mut() else { return false };
    let before = store.requests().len();
    let screened = file_if_refused_in(store, inner);
    if screened {
        let listed = store.requests().len() > before;
        store.save();
        if listed {
            let name = crate::engine::dm::dm_display_name(gs, &inner.from);
            gs.shell.pending_notices.push(i18n::tf("chat.safety.wants_contact", &[("name", &name)]));
        }
    }
    screened
}

/// The same rule on any server's store (the active one above, or a parked server's,
/// engine/bg_connections.rs); the caller saves. Control messages and contact requests are never
/// screened here: they carry no words of the sender's, and the friendship handshake rides them.
/// Under "Nobody" nothing is listed either (the server turns contact requests away there too);
/// the text is still dropped. Whether the sender shares a group with us is the server's call
/// (`LET_THROUGH_SHARES_GROUP`, 10m R8).
pub(crate) fn file_if_refused_in(store: &mut DmStore, inner: &DmInner) -> bool {
    use crate::net::dm_pq::{CTL_FOLLOW, CTL_FRIEND_CERT, CTL_UNFOLLOW};
    let control = [CTL_FOLLOW, CTL_UNFOLLOW, CTL_FRIEND_CERT].contains(&inner.text.as_str())
        || inner.text.starts_with(crate::net::reach::CONTACT_REQUEST_MARKER);
    if control {
        return false;
    }
    let admits_text = store.admits_dm_from(&inner.from, LET_THROUGH_SHARES_GROUP);
    // A voice message (2026-12-08) also meets our voice-message setting: one it refuses is dropped
    // here, never stored or played, whatever flag the sender's app put on it. Someone our message
    // setting lets in is not listed as a request for it (they can write to us already).
    let voice = crate::net::dm_pq::file_marker_voice_ms(&inner.text).is_some();
    if voice && !store.admits_from(ReachKind::VoiceMessage, &inner.from, LET_THROUGH_SHARES_GROUP) {
        if !admits_text && store.reach_settings().unwrap_or_default().message != Audience::Nobody {
            store.add_request(ContactRequest { key: inner.from.clone(), ts: inner.ts, pass: String::new() });
        }
        return true;
    }
    if admits_text {
        return false;
    }
    let nobody = store.reach_settings().unwrap_or_default().message == Audience::Nobody;
    // A gift (2026-12-12, pages/give_made.rs) to someone who takes them: kept, not screened into
    // Requests, because its text is the file's key and the giver's promise, and the relay let it
    // through only because the server names us as a receiver (relay/handlers/reach.rs). Only a gift
    // file passes, only when this app's own data names us too, and never under "Nobody".
    if !nobody && crate::net::dm_pq::file_marker_given(&inner.text).is_some() && takes_gifts(&inner.to) {
        return false;
    }
    if !nobody {
        store.add_request(ContactRequest { key: inner.from.clone(), ts: inner.ts, pass: String::new() });
    }
    true
}

/// Whether `key` is one of the people this app's data/contributions.json names to receive gifts
/// (`send_to`). Read when a stranger's gift arrives, which is rare, so never kept.
pub(crate) fn takes_gifts(key: &str) -> bool {
    humanity_core::credits::load_give_setup(&humanity_core::storage::data_dir()).send_to.iter().any(|s| s.key == key)
}

/// What became of a contact request on arrival.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Arrival {
    /// Not a request, a pass that does not check out, or "Nobody": nothing kept.
    Dropped,
    /// Listed under Requests (`true` when it is a new entry).
    Listed(bool),
    /// We already follow them (we asked them too): their request is their answer, and the
    /// friendship completes without a list entry.
    Completes,
    /// Our own request, echoed from another of our devices: its pass and our follow are recorded.
    OwnEcho,
}

/// Does a request from `key` make us friends with nothing to accept (BUG-748; the website's
/// `requestSettlesItself`)? When we follow them already: we asked them too, so their request is
/// their answer. Not while our pass to them is held back, by the protected setup (`may_complete`) or
/// because our other device withdrew it (10m R3): see [`contact_request_in`]. A block took the follow
/// back, and their request off the list.
fn settles_itself(store: &DmStore, key: &str, may_complete: bool) -> bool {
    store.is_following(key) && may_complete && !store.changed_elsewhere(key)
}

/// A contact request (a verified DM whose text carries the marker) on any server's store; the
/// caller saves. The pass must be the SIGNED sender's, for us, on this store's server; one that
/// is not is dropped with the request. `me` is our key. `may_complete` says whether a request
/// from someone we already follow may finish the friendship by itself: false while the protected
/// setup is on and they are not on its approved list (`ProtectedSetup::pass_allowed`), because
/// finishing it then would store their pass and count them a friend while our own pass to them
/// is refused, leaving them stuck as half a friend; such a request is listed instead, where
/// Accept asks for the PIN (10h: "Contact requests show the name with Accept (needs the PIN)").
/// One from somebody whose pass our other device withdrew (10m R3) is listed for the same reason:
/// ours is held back until the person says otherwise, and Accept is their word.
pub(crate) fn contact_request_in(store: &mut DmStore, me: &str, inner: &DmInner, may_complete: bool) -> Arrival {
    let Some((_claimed_name, pass)) = crate::net::reach::parse_contact_request_text(&inner.text) else { return Arrival::Dropped };
    if inner.from == me {
        // Ours, from another device: the pass it gave is ours to withdraw later, and asking is
        // following.
        let Ok((given, _)) = humanity_protocol::pq_crypto::parse_friend_cert(&pass) else { return Arrival::Dropped };
        // 10n N4, the same echo rule as for any pass of ours: one this device is withdrawing
        // (10m R5) brings nothing back, not even the follow; one allowing more than the choice for
        // them is withdrawn at once, never recorded.
        if store.pending_withdrawals().contains(&given.serial) {
            return Arrival::OwnEcho;
        }
        store.follow(&inner.to, inner.ts);
        if crate::net::reach::grants_beyond(&given.may.wire(), &store.intended_may_wire(&inner.to)) {
            store.withdraw_serial(&given.serial);
        } else {
            store.record_pass_sent(&inner.to, SentPass { serial: given.serial, may: given.may.wire(), at: inner.ts });
            // An echo of a pass to them: the device that knows has spoken (10m R3).
            store.clear_changed_elsewhere(&inner.to);
        }
        return Arrival::OwnEcho;
    }
    // Any server address the pass names: the relay is the judge of its own names.
    if let Err(e) = humanity_protocol::pq_crypto::verify_friend_cert(&inner.from, me, &pass) {
        log::warn!("contact request from {}… dropped: its pass failed its check ({e:?})", humanity_core::text::prefix(&inner.from, 12));
        return Arrival::Dropped;
    }
    if settles_itself(store, &inner.from, may_complete) {
        store.store_cert_from(&inner.from, &pass);
        store.set_follower(&inner.from, true);
        store.remove_request(&inner.from);
        return Arrival::Completes;
    }
    if store.reach_settings().unwrap_or_default().message == Audience::Nobody {
        return Arrival::Dropped;
    }
    Arrival::Listed(store.add_request(ContactRequest { key: inner.from.clone(), ts: inner.ts, pass }))
}

/// A contact request on the active server: listed (with a notice when new), or completing a
/// friendship we had asked for ourselves (our pass goes to them if they have none from us yet,
/// carrying theirs past their gate).
pub(crate) fn ingest_contact_request(gs: &mut GuiState, inner: &DmInner) {
    let me = gs.profile.profile_public_key.clone();
    let may_complete = gs.chat.protected.setup.pass_allowed(&inner.from);
    let Some(store) = gs.chat.dm_store.as_mut() else { return };
    let arrival = contact_request_in(store, &me, inner, may_complete);
    store.save();
    match arrival {
        Arrival::Listed(true) => {
            let name = crate::engine::dm::dm_display_name(gs, &inner.from);
            gs.shell.pending_notices.push(i18n::tf("chat.safety.request_came_app", &[("name", &name)]));
        }
        Arrival::Completes => {
            // Their pass reached us with it (10m R7): ours rides it past their gate now.
            gs.chat.reach.pass_refused.remove(&inner.from);
            crate::engine::dm::send_friend_cert(gs, &inner.from);
            crate::engine::dm::refresh_social_mirrors(gs);
        }
        Arrival::OwnEcho => {
            crate::engine::dm::send_pending_withdrawals(gs);
            crate::engine::dm::refresh_social_mirrors(gs);
        }
        Arrival::Dropped | Arrival::Listed(false) => {}
    }
}

/// On a new member list: drop requests from people who have since become friends (our settings
/// now let them message us and we follow them).
///
/// First, requests that waited though we follow who sent them, from before BUG-748 or from while our
/// pass was held back: taken as their follow, before the passes owed go, so ours rides theirs.
pub(crate) fn settle_requests(gs: &mut GuiState) {
    if let Some(store) = gs.chat.dm_store.as_mut() {
        let setup = &gs.chat.protected.setup;
        let ready: Vec<String> =
            store.requests().iter().filter(|r| !r.pass.is_empty() && settles_itself(store, &r.key, setup.pass_allowed(&r.key))).map(|r| r.key.clone()).collect();
        for key in &ready {
            take_listed_request(store, key);
            gs.chat.reach.pass_refused.remove(key);
        }
        if !ready.is_empty() {
            store.save();
            crate::engine::dm::refresh_social_mirrors(gs);
        }
    }
    let keyed: Vec<(String, bool)> = gs
        .chat.dm_store
        .as_ref()
        .map(|s| s.requests().iter().map(|r| (r.key.clone(), shares_group(gs, &r.key))).collect())
        .unwrap_or_default();
    let Some(store) = gs.chat.dm_store.as_mut() else { return };
    let settled: Vec<String> =
        keyed.into_iter().filter(|(k, shares)| store.is_friend(k) && store.admits_dm_from(k, *shares)).map(|(k, _)| k).collect();
    for key in &settled {
        store.remove_request(key);
    }
    if !settled.is_empty() {
        store.save();
    }
}

/// The name a request shows: the one the server's member list holds for its (signed) key, with
/// `true`; never the name a request claimed. Someone not on the list right now shows the start
/// of their key, with `false`.
pub(crate) fn request_name(gs: &GuiState, req: &ContactRequest) -> (String, bool) {
    member_name(gs, &req.key)
}

/// The name the server's member list holds for `key`, with `true`; otherwise the start of the
/// key, with `false`. Also the name Block keeps with a person (step C).
pub(crate) fn member_name(gs: &GuiState, key: &str) -> (String, bool) {
    match gs.chat.chat_users.iter().find(|u| u.public_key == key) {
        Some(u) if !u.name.is_empty() && u.name != "Anonymous" => (u.name.clone(), true),
        _ => (key.chars().take(8).collect(), false),
    }
}

// ── Sending, Accept, Ignore ─────────────────────────────────────────────────

/// The two `dm_put` frames of a contact request to `peer` (theirs, flagged `contact_request`, and
/// our self-copy, so our other devices learn the pass we gave), and the pass to record once the
/// server took theirs (10l). The pass is ours for them, with the default `may` (step A): asking
/// someone to connect is consenting to hear back from them.
pub(crate) fn contact_request_puts(gs: &GuiState, peer: &str) -> Result<(serde_json::Value, serde_json::Value, SentPass), String> {
    if crate::engine::block::is_blocked(gs, peer) {
        return Err(i18n::t("chat.safety.blocked_first").into());
    }
    if !gs.identity.peer_kyber_keys.contains_key(peer) {
        return Err(i18n::t("chat.safety.request_no_card").into());
    }
    // Step F's recovery-phrase guard: a request carries our name, so a name holding the phrase stops it.
    if crate::engine::warnings::holds_own_phrase(gs, &[&gs.profile.user_name]) {
        return Err(crate::net::warnings::guard_line().into());
    }
    let (pass, sent) = crate::engine::dm::mint_pass(gs, peer, &humanity_protocol::pq_crypto::FRIEND_PASS_DEFAULT_MAY)
        .ok_or(i18n::t("chat.safety.request_no_server"))?;
    let text = crate::net::reach::contact_request_text(&gs.profile.user_name, &pass);
    let (mut theirs, ours) = crate::engine::dm::control_puts_at(gs, peer, &text, None, sent.at).ok_or(i18n::t("chat.safety.request_not_sealed"))?;
    theirs["contact_request"] = serde_json::Value::Bool(true);
    Ok((theirs, ours, sent))
}

/// What a contact request says while a request or pass to that person still waits for the server's
/// answer (10m R6, word for word as the web chat says it): one on its way per friend at a time.
pub(crate) fn still_waiting() -> &'static str {
    i18n::t("chat.safety.request_waiting")
}

/// How long after the person's own Follow, or the refusal of a message they wrote, a refusal still
/// counts as theirs (`ReachUi::wants_request`). The relay refuses a put the moment it arrives, so
/// a refusal that is the person's comes within a second; a pass put to them that was on its way
/// then is answered within `ANSWER_WAIT` (30 s), when `ask_by_itself` runs again. Twice that, so
/// such a pass's silence still finds the mark.
pub(crate) const ACT_WAIT: std::time::Duration = std::time::Duration::from_secs(2 * crate::net::put_answers::ANSWER_WAIT.as_secs());

/// The person just did something toward `peer` that their gate may refuse: followed them (Follow
/// back, a friend code: engine/dm.rs `set_follow`), or wrote them a message that was refused. A
/// refusal for `peer` within `ACT_WAIT` sends the contact request by itself (`ask_by_itself`).
pub(crate) fn wants_request(gs: &mut GuiState, peer: &str) {
    gs.chat.reach.wants_request.insert(peer.to_string(), std::time::Instant::now());
}

/// THE CONTACT REQUEST GOES BY ITSELF (operator, 2026-12-20: "it seems silly to have this extra
/// step. Obviously I want to send the request."; docs/design/blocking-and-safe-mode.md 10c,
/// "Changed 2026-12-20"). Until then a refusal offered a Send request button, a second step after
/// the person had already chosen to follow or write. Now, when `peer`'s gate refused something and
/// the person's own act is behind it (`wants_request`, fresh), the request goes, exactly as the
/// card's Add sends it: only their name and a pass, which they accept or ignore, so nothing about
/// their protection changes. Once per person: never while a request or pass to them waits for its
/// answer (R6; this runs again when that answer comes, engine/put_answer.rs), never once one was
/// sent this run (`Refusal::RequestSent`), and never to someone not taking requests. With the
/// protected setup on, the request needs the PIN, so the prompt opens as the button's tap did.
/// Why one could not go is the notice's status line; the person's next message tries again.
pub(crate) fn ask_by_itself(gs: &mut GuiState, peer: &str) {
    use crate::net::reach::Refusal;
    let fresh = gs.chat.reach.wants_request.get(peer).is_some_and(|at| at.elapsed() < ACT_WAIT);
    let state = gs.chat.reach.refused.get(peer).copied();
    // One went already, or none may (nor to someone blocked since): the person's act is answered, and
    // nothing is kept for later (so a request the server then does not confirm waits for their next
    // message, as the notice says, instead of going again on an older act).
    let none_may = matches!(state, Some(Refusal::RequestSent | Refusal::NotTakingRequests)) || crate::engine::block::is_blocked(gs, peer);
    if !fresh || none_may {
        gs.chat.reach.wants_request.remove(peer);
        return;
    }
    // Nothing of theirs refused yet (the refusal comes right after), or only a voice message: kept.
    if state != Some(Refusal::Refused) {
        return;
    }
    if gs.chat.pending_puts.has_peer(peer) {
        return; // kept: the answer to what is on its way brings this back (put_answer.rs)
    }
    gs.chat.reach.wants_request.remove(peer);
    if let Err(why) = send_contact_request(gs, peer) {
        gs.chat.reach.status = why;
    }
}

/// Send `peer` a contact request: the card's Add, and by itself after the person's own Follow or
/// message was refused (`ask_by_itself`). The pass in it counts as given, and asking counts as
/// following them, only once the server took the request (10l; 10m R1, as on the web:
/// engine/put_answer.rs), and from then Unfollow withdraws it like any other; one not taken
/// records nothing, follows no one, and the notice says the next message sends it again. Refused
/// while a request or pass to them still waits for its answer (R6).
pub(crate) fn send_contact_request(gs: &mut GuiState, peer: &str) -> Result<(), String> {
    // They asked us first, and now we ask them: both have said yes, so this is our Accept (BUG-748),
    // and no request goes.
    if gs.chat.dm_store.as_ref().is_some_and(|s| s.requests().iter().any(|r| r.key == peer && !r.pass.is_empty())) {
        accept_request(gs, peer);
        return Ok(());
    }
    // Step G: asking is following and gives them a pass, so with the protected setup on it
    // needs the PIN; nothing is sent until it has been entered (the prompt is open now).
    if !crate::engine::protected::allows(gs, crate::net::protected::ProtectedAction::SendRequest(peer.to_string())) {
        return Ok(());
    }
    if !crate::engine::dm::ensure_dm_store(gs) {
        return Err(i18n::t("chat.safety.unlock_and_connect").into());
    }
    if gs.chat.pending_puts.has_peer(peer) {
        return Err(still_waiting().into());
    }
    // Their key card, asked for now if it is not here, so trying again in a moment works.
    crate::engine::key_cards::want(gs, peer, false);
    let (theirs, ours, sent) = contact_request_puts(gs, peer)?;
    if !crate::engine::dm::send_held(gs, peer, theirs, ours, sent, crate::net::put_answers::Held::Request) {
        return Err(i18n::t("server_settings.admin_api.connect_first").into());
    }
    gs.chat.reach.refused.insert(peer.to_string(), crate::net::reach::Refusal::RequestSent);
    gs.chat.reach.status.clear();
    Ok(())
}

/// Accept `key`'s request: follow them back, which makes the two of you friends. The request
/// stands for their follow, and the pass it brought is now held, so our pass and our follow go
/// to them carrying it (`friend_cert`, engine/dm.rs `control_puts`) past their own gate.
pub(crate) fn accept_request(gs: &mut GuiState, key: &str) {
    // Step G: accepting makes a friend, so with the protected setup on it needs the PIN.
    if !crate::engine::protected::allows(gs, crate::net::protected::ProtectedAction::AcceptRequest(key.to_string())) {
        return;
    }
    if !crate::engine::dm::ensure_dm_store(gs) {
        return;
    }
    if gs.chat.dm_store.as_ref().is_some_and(|s| s.requests().iter().any(|r| r.key == key)) {
        crate::engine::dm::person_chose(gs, key); // the person's own choice, made here (10m)
    }
    let at = crate::engine::block::date_for(gs, key);
    let Some(store) = gs.chat.dm_store.as_mut() else { return };
    let Some(req) = store.remove_request(key) else { return };
    if !req.pass.is_empty() {
        store.store_cert_from(key, &req.pass);
    }
    store.set_follower(key, true);
    store.follow(key, at);
    store.save();
    crate::engine::dm::send_friend_cert(gs, key);
    let _ = crate::engine::dm::send_dm_control(gs, key, crate::net::dm_pq::CTL_FOLLOW, None);
    crate::engine::dm::refresh_social_mirrors(gs);
    gs.chat.reach.status.clear();
}

/// Following somebody who asked us is accepting them, whichever button it was (BUG-748): their
/// listed request, when it carries a pass, is taken as their follow, so what `set_follow` sends them
/// presents it. One that is only a message our settings refused carries none and stays. The caller
/// saves.
pub(crate) fn take_listed_request(store: &mut DmStore, key: &str) {
    if store.requests().iter().any(|r| r.key == key && !r.pass.is_empty()) {
        if let Some(req) = store.remove_request(key) {
            store.store_cert_from(key, &req.pass);
            store.set_follower(key, true);
        }
    }
}

/// Ignore `key`'s request: it leaves the list with the pass it brought, and no one is told.
pub(crate) fn ignore_request(gs: &mut GuiState, key: &str) {
    if let Some(store) = gs.chat.dm_store.as_mut() {
        store.remove_request(key);
        store.save();
    }
}

/// Tick or untick one of a friend's three ticks in "People I choose" (10c-ii): the choice is kept
/// with its time and goes to my other devices in a note, and the passes follow it (10n,
/// engine/choice.rs `make`): any pass allowing what was just unticked is withdrawn at once, and
/// a pass allowing exactly what is ticked now goes out.
///
/// 10n N6: a friend marked "changed on my other device" (10m R3) is drawn with nothing ticked
/// (Settings > Safety, `chosen_rows`), because this device does not know the choice made there;
/// a tick here starts from that, so it gives exactly what is ticked and never gives back what the
/// other device took away.
pub(crate) fn set_tick(gs: &mut GuiState, peer: &str, kind: ReachKind, on: bool) {
    // Step G: while the protected setup is on, changing a tick needs the PIN.
    if !crate::engine::protected::allows(gs, crate::net::protected::ProtectedAction::Tick(peer.to_string(), kind, on)) {
        return;
    }
    let Some(store) = gs.chat.dm_store.as_ref() else { return };
    let mut ticks = if store.changed_elsewhere(peer) { crate::net::reach::FriendTicks::NONE } else { store.ticks(peer) };
    ticks.set(kind, on);
    // The person's own choice for them, made here (10m R3, R7): the pass goes out from it.
    crate::engine::dm::person_chose(gs, peer);
    crate::engine::choice::make(gs, peer, &crate::net::reach::intended_may_wire(ticks));
}

/// The Requests list, contact requests and the refusal notice without a socket.
#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use humanity_protocol::pq_crypto::{derive_dilithium_seed, verify_friend_cert, DilithiumKeypair};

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

    pub(crate) fn inner(from: &str, to: &str, text: &str) -> DmInner {
        DmInner { from: from.into(), to: to.into(), ts: 7, text: text.into(), sig_b64: format!("{from}{to}{text}"), cert: None }
    }

    /// A signed-in app for `seed` / `me` on SERVER, with its own DM store (a unique file name).
    pub(crate) fn app(me: &str, keys: &crate::net::keys::IdentityKeys, tag: &str) -> GuiState {
        let mut gs = GuiState::default();
        gs.profile.profile_public_key = me.to_string();
        gs.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(keys.secret());
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
        let mut store = DmStore::load(keys, me, &format!("wss://{tag}-{nanos}.example"));
        store.set_pass_server(SERVER);
        gs.chat.dm_store = Some(store);
        gs
    }

    fn kyber_of(keys: &crate::net::keys::IdentityKeys) -> String {
        keys.dm_keypair().unwrap().public_base64()
    }

    /// Open a `dm_put` frame's envelope with the recipient's seed and verify its signature.
    fn open(put: &serde_json::Value, keys: &crate::net::keys::IdentityKeys) -> DmInner {
        let me = keys.dm_keypair().unwrap();
        crate::net::dm_pq::parse_verify_inner(&crate::net::dm_pq::open_v2(&me, put["content"].as_str().unwrap()).unwrap()).unwrap()
    }

    /// THE ROUND TRIP (10c, amended): Ann's request to Ben is a signed sealed DM flagged
    /// `contact_request`, carrying her pass for him; Ben's app verifies it and lists Ann by the
    /// name the member list holds for her key (not the one she claimed), never as a message;
    /// Accept makes them friends, and Ben's reply carries Ann's pass as `friend_cert`, the pass
    /// Ann's relay checks. A request whose pass is someone else's, or not for Ben, is dropped;
    /// our own request echoed from another device records the pass we gave.
    /// Seen red 2026-10-09 with `accept_request` not storing the request's pass: "the reply
    /// carries Ann's pass", `friend_cert` None.
    #[test]
    fn a_contact_request_round_trip() {
        let (ann_seed, ann) = identity(101);
        let (ben_seed, ben) = identity(102);
        let (cy_seed, cy) = identity(103);
        let mut ann_app = app(&ann, &ann_seed, "reach-ann");
        ann_app.profile.user_name = "Ann".into();
        ann_app.identity.peer_kyber_keys.insert(ben.clone(), kyber_of(&ben_seed));
        let mut ben_app = app(&ben, &ben_seed, "reach-ben");
        ben_app.identity.peer_kyber_keys.insert(ann.clone(), kyber_of(&ann_seed));
        ben_app.chat.chat_users.push(crate::gui::ChatUser { name: "Ann_K".into(), public_key: ann.clone(), role: String::new(), status: "online".into() });

        let (theirs, ours, sent) = contact_request_puts(&ann_app, &ben).unwrap();
        assert_eq!((theirs["to"].as_str(), theirs["contact_request"].as_bool()), (Some(ben.as_str()), Some(true)), "flagged, to Ben");
        assert!(theirs.get("friend_cert").is_none(), "Ann holds no pass of Ben's yet");
        let arrived = open(&theirs, &ben_seed);
        assert_eq!(arrived.from, ann, "the signature says who asked");
        let (claimed, pass) = crate::net::reach::parse_contact_request_text(&arrived.text).unwrap();
        assert_eq!(claimed, "Ann");
        assert_eq!(verify_friend_cert(&ann, &ben, &pass).map(|p| p.serial), Ok(sent.serial.clone()), "her pass, for Ben, on this server");
        assert_eq!(open(&ours, &ann_seed).text, arrived.text, "her self-copy holds the same request");

        assert!(!crate::engine::dm::ingest_dm(&mut ben_app, &arrived), "a request is never a message");
        let store = ben_app.chat.dm_store.as_ref().unwrap();
        assert!(store.conversation(&ann).is_empty());
        assert_eq!(store.requests().len(), 1, "it is listed");
        assert_eq!(request_name(&ben_app, &store.requests()[0]), ("Ann_K".to_string(), true), "by the member list's name for her key");
        assert_eq!(store.cert_for(&ann), None, "her pass is not held until Accept");

        accept_request(&mut ben_app, &ann);
        let store = ben_app.chat.dm_store.as_ref().unwrap();
        assert!(store.requests().is_empty() && store.is_friend(&ann), "Accept makes them friends");
        let (reply, _) = crate::engine::dm::control_puts(&ben_app, &ann, crate::net::dm_pq::CTL_FOLLOW, None).unwrap();
        assert_eq!(reply["friend_cert"].as_str(), Some(pass.as_str()), "the reply carries Ann's pass");

        // Ann's own request echoed to her other device: the pass she gave is recorded.
        let mut ann_other = app(&ann, &ann_seed, "reach-ann2");
        assert_eq!(contact_request_in(ann_other.chat.dm_store.as_mut().unwrap(), &ann, &open(&ours, &ann_seed), true), Arrival::OwnEcho);
        let store = ann_other.chat.dm_store.as_ref().unwrap();
        assert_eq!(store.passes_sent_to(&ben).iter().map(|p| p.serial.clone()).collect::<Vec<_>>(), vec![sent.serial.clone()]);
        assert!(store.is_following(&ben), "asking is following");

        // A pass that is not the signed sender's, or not for Ben, is dropped with the request.
        let cy_pass = humanity_protocol::pq_crypto::build_friend_cert(cy_seed.secret(), SERVER, &cy, &ben, &"cc".repeat(16), &humanity_protocol::pq_crypto::FRIEND_PASS_DEFAULT_MAY).unwrap();
        let forged = inner(&ann, &ben, &crate::net::reach::contact_request_text("Ann", &cy_pass));
        let mut ben_fresh = app(&ben, &ben_seed, "reach-ben2");
        assert_eq!(contact_request_in(ben_fresh.chat.dm_store.as_mut().unwrap(), &ben, &forged, true), Arrival::Dropped, "someone else's pass");
        let for_cy = humanity_protocol::pq_crypto::build_friend_cert(ann_seed.secret(), SERVER, &ann, &cy, &"dd".repeat(16), &humanity_protocol::pq_crypto::FRIEND_PASS_DEFAULT_MAY).unwrap();
        let misaddressed = inner(&ann, &ben, &crate::net::reach::contact_request_text("Ann", &for_cy));
        assert_eq!(contact_request_in(ben_fresh.chat.dm_store.as_mut().unwrap(), &ben, &misaddressed, true), Arrival::Dropped, "a pass for someone else");
        assert!(ben_fresh.chat.dm_store.as_ref().unwrap().requests().is_empty());

        for a in [&ann_app, &ben_app, &ann_other, &ben_fresh] {
            a.chat.dm_store.as_ref().unwrap().remove_file_for_test();
        }
    }

    /// BUG-748: TWO PEOPLE WHO FOLLOW EACH OTHER ARE FRIENDS, whichever follow or request came first.
    /// Ann's request reaches Ben, who follows her already: friends, nothing listed. It reaches Cy, who
    /// does not: listed, and his Follow, not only his Accept, takes it, with her pass on his reply. A
    /// listed message with no pass is not taken: she only wrote. The website's twins are in
    /// scripts/tests/reach-web.test.js.
    #[test]
    fn following_each_other_makes_friends_whichever_came_first() {
        let ((ann_seed, ann), (ben_seed, ben), (cy_seed, cy)) = (identity(151), identity(152), identity(153));
        let mut ann_app = app(&ann, &ann_seed, "each-ann");
        ann_app.profile.user_name = "Ann".into();
        for (seed, key) in [(&ben_seed, &ben), (&cy_seed, &cy)] {
            ann_app.identity.peer_kyber_keys.insert(key.clone(), kyber_of(seed));
        }
        let ask = |seed: &crate::net::keys::IdentityKeys, key: &str| open(&contact_request_puts(&ann_app, key).unwrap().0, seed);
        let (to_ben, to_cy) = (ask(&ben_seed, &ben), ask(&cy_seed, &cy));
        let pass_in = |inner: &DmInner| crate::net::reach::parse_contact_request_text(&inner.text).unwrap().1;

        let mut ben_app = app(&ben, &ben_seed, "each-ben");
        ben_app.identity.peer_kyber_keys.insert(ann.clone(), kyber_of(&ann_seed));
        crate::engine::dm::set_follow(&mut ben_app, &ann, true);
        crate::engine::dm::ingest_dm(&mut ben_app, &to_ben);
        let store = ben_app.chat.dm_store.as_ref().unwrap();
        assert!(store.requests().is_empty() && store.is_friend(&ann), "her request is her answer");
        assert_eq!(store.cert_for(&ann), Some(pass_in(&to_ben).as_str()));

        // My other device withdrew my pass to her: mine is held back, so her request waits for me.
        let mut marked = app(&ben, &ben_seed, "each-marked");
        marked.identity.peer_kyber_keys.insert(ann.clone(), kyber_of(&ann_seed));
        let store = marked.chat.dm_store.as_mut().unwrap();
        store.set_following(&ann, true);
        store.record_pass_sent(&ann, SentPass { serial: "ab".repeat(16), may: "invite,message".into(), at: 0 });
        crate::engine::dm::withdrawal_confirmed(&mut marked, &serde_json::json!({ "type": "cert_revoked", "serial": "ab".repeat(16) }));
        assert!(marked.chat.dm_store.as_ref().unwrap().changed_elsewhere(&ann), "marked");
        crate::engine::dm::ingest_dm(&mut marked, &to_ben);
        let store = marked.chat.dm_store.as_ref().unwrap();
        assert!(store.requests().len() == 1 && !store.is_friend(&ann), "listed: Accept is the person's word");
        accept_request(&mut marked, &ann);
        let store = marked.chat.dm_store.as_ref().unwrap();
        assert!(store.is_friend(&ann) && !store.changed_elsewhere(&ann));

        let mut cy_app = app(&cy, &cy_seed, "each-cy");
        cy_app.identity.peer_kyber_keys.insert(ann.clone(), kyber_of(&ann_seed));
        crate::engine::dm::ingest_dm(&mut cy_app, &to_cy);
        assert_eq!(cy_app.chat.dm_store.as_ref().unwrap().requests().len(), 1, "a stranger's is listed");
        crate::engine::dm::set_follow(&mut cy_app, &ann, true);
        let store = cy_app.chat.dm_store.as_ref().unwrap();
        assert!(store.requests().is_empty() && store.is_friend(&ann), "his Follow is his Accept");
        let (reply, _) = crate::engine::dm::control_puts(&cy_app, &ann, crate::net::dm_pq::CTL_FOLLOW, None).unwrap();
        assert_eq!(reply["friend_cert"].as_str(), Some(pass_in(&to_cy).as_str()), "his reply carries her pass");

        // Dee has both listed: asking Ann back is accepting her too, and no request goes. Ann's was
        // left waiting beside a follow in Eli's app from before this: the next sweep settles it.
        let ((dee_seed, dee), (eli_seed, eli)) = (identity(154), identity(155));
        let mut dee_app = app(&dee, &dee_seed, "each-dee");
        let mut eli_app = app(&eli, &eli_seed, "each-eli");
        for (seed, key, their) in [(&dee_seed, &dee, &mut dee_app), (&eli_seed, &eli, &mut eli_app)] {
            ann_app.identity.peer_kyber_keys.insert(key.clone(), kyber_of(seed));
            their.identity.peer_kyber_keys.insert(ann.clone(), kyber_of(&ann_seed));
            let request = open(&contact_request_puts(&ann_app, key).unwrap().0, seed);
            crate::engine::dm::ingest_dm(their, &request);
            assert_eq!(their.chat.dm_store.as_ref().unwrap().requests().len(), 1);
        }
        assert_eq!(send_contact_request(&mut dee_app, &ann), Ok(()));
        eli_app.chat.dm_store.as_mut().unwrap().set_following(&ann, true);
        settle_requests(&mut eli_app);
        for their in [&dee_app, &eli_app] {
            let store = their.chat.dm_store.as_ref().unwrap();
            assert!(store.requests().is_empty() && store.is_friend(&ann) && store.cert_for(&ann).is_some());
            store.remove_file_for_test();
        }
        assert_ne!(dee_app.chat.reach.refused.get(&ann), Some(&crate::net::reach::Refusal::RequestSent), "no request went");
        // Eli's follow was turned away long ago, so his pass is all that comes to Ann: it is his follow too.
        let his = humanity_protocol::pq_crypto::build_friend_cert(eli_seed.secret(), SERVER, &eli, &ann, &"ee".repeat(16), &humanity_protocol::pq_crypto::FRIEND_PASS_DEFAULT_MAY).unwrap();
        crate::engine::dm::set_follow(&mut ann_app, &eli, true);
        crate::engine::dm::ingest_dm(&mut ann_app, &DmInner { cert: Some(his), ..inner(&eli, &ann, crate::net::dm_pq::CTL_FRIEND_CERT) });
        assert!(ann_app.chat.dm_store.as_ref().unwrap().is_friend(&eli), "friends on both sides");

        // A block: Ann's request is gone with it, and neither a new one nor a sweep makes a friend.
        crate::engine::block::block(&mut ben_app, &ann);
        crate::engine::dm::ingest_dm(&mut ben_app, &DmInner { ts: 8, ..to_ben.clone() });
        settle_requests(&mut ben_app);
        let store = ben_app.chat.dm_store.as_ref().unwrap();
        assert!(store.requests().is_empty() && !store.is_friend(&ann), "blocked, she is no friend");

        crate::engine::dm::ingest_dm(&mut cy_app, &inner(&ben, &cy, "hello"));
        crate::engine::dm::set_follow(&mut cy_app, &ben, true);
        let store = cy_app.chat.dm_store.as_ref().unwrap();
        assert!(!store.is_friend(&ben) && store.requests().len() == 1, "Ben only wrote: following him asks him");
        for a in [&ann_app, &ben_app, &cy_app, &marked] {
            a.chat.dm_store.as_ref().unwrap().remove_file_for_test();
        }
    }

    /// One contact request each way between the two apps (BUG-748), each sealed and signed by that app's
    /// own code; what it holds and how the website's half is written: scripts/tests/reach-web.test.js.
    const PAIR: &str = "scripts/tests/fixtures/contact-request-pair-v1.json";
    fn pair() -> serde_json::Value {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join(PAIR);
        serde_json::from_str(&std::fs::read_to_string(path).expect("the pair is there")).expect("the pair is JSON")
    }
    /// The app's person of the pair, who knows the website's: (app, their keys, their key, the website's key).
    fn pairs_app(fx: &serde_json::Value, tag: &str) -> (GuiState, crate::net::keys::IdentityKeys, String) {
        let byte = |half: &str| u8::try_from(fx[half]["seed"].as_u64().unwrap()).unwrap();
        let ((my_seed, me), (web_seed, web)) = (identity(byte("app")), identity(byte("web")));
        assert_eq!(fx["server"], SERVER);
        let mut gs = app(&me, &my_seed, tag);
        gs.profile.user_name = "Abe_App".into();
        gs.identity.peer_kyber_keys.insert(web.clone(), kyber_of(&web_seed));
        (gs, my_seed, web)
    }

    /// WRITES the app's half of the pair, keeping the website's as it is. Run it only on purpose.
    #[test]
    #[ignore = "writes the app's half of contact-request-pair-v1.json; run: node scripts/lib-tests.js --crate humanity-engine write_the_apps_request --ignored"]
    fn write_the_apps_request() {
        let mut fx = pair();
        let (gs, _, web) = pairs_app(&fx, "pair-write");
        let (theirs, _, _) = contact_request_puts(&gs, &web).unwrap();
        fx["app"]["key"] = gs.profile.profile_public_key.clone().into();
        fx["app"]["content"] = theirs["content"].clone();
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join(PAIR);
        std::fs::write(path, serde_json::to_string_pretty(&fx).unwrap() + "\n").unwrap();
        gs.chat.dm_store.as_ref().unwrap().remove_file_for_test();
    }

    /// SOMEBODY IN THE APP AND SOMEBODY ON THE WEBSITE who ask each other at once are friends (BUG-748):
    /// the website's own request, taken in by the app that follows them; listed first and then followed;
    /// and by an app that blocked them, where nothing changes. The website's half of this is
    /// scripts/tests/reach-web.test.js, "somebody on the website and somebody in the app ...".
    #[test]
    fn asking_across_the_two_apps_makes_friends() {
        let fx = pair();
        let content = fx["web"]["content"].as_str().unwrap();
        for (tag, followed, blocked) in [("pair-once", true, false), ("pair-later", false, false), ("pair-shut", false, true)] {
            let (mut gs, my_seed, web) = pairs_app(&fx, tag);
            assert_eq!(fx["web"]["key"], web.as_str(), "the same person in both apps");
            let request = open(&serde_json::json!({ "content": content }), &my_seed);
            assert_eq!(request.from, web, "the website's signature says who asked");
            if followed {
                crate::engine::dm::set_follow(&mut gs, &web, true);
            }
            if blocked {
                crate::engine::block::block(&mut gs, &web);
            }
            crate::engine::dm::ingest_dm(&mut gs, &request);
            let store = gs.chat.dm_store.as_ref().unwrap();
            assert_eq!((store.requests().len(), store.is_friend(&web)), (usize::from(!followed && !blocked), followed), "{tag}");
            if !followed && !blocked {
                crate::engine::dm::set_follow(&mut gs, &web, true);
            }
            let store = gs.chat.dm_store.as_ref().unwrap();
            assert_eq!((store.requests().len(), store.is_friend(&web), store.cert_for(&web).is_some()), (0, !blocked, !blocked), "{tag}");
            store.remove_file_for_test();
        }
    }

    /// A voice message meets our own voice-message row on arrival (2026-12-08), whatever flag the
    /// sender's app put on it: one the row refuses is never stored, from a friend as much as from a
    /// stranger; a stranger our message row would refuse too is listed as a request (name only), one
    /// it lets in is not (they can write to us already); under Nobody for messages nothing is listed.
    /// A refused voice message marks the conversation with its own notice, and a refused text after
    /// it turns that into the offer of a contact request.
    /// Seen red 2026-12-08 with the voice check taken out of `file_if_refused_in`: "a friend's voice
    /// message under Nobody is not stored" failed (ingest_dm stored it).
    #[test]
    fn voice_messages_meet_their_own_row() {
        use crate::net::reach::{Refusal, ReachSettings};
        let (my_seed, me) = identity(95);
        let (_s, stranger) = identity(96);
        let (_f, friend) = identity(97);
        let mut gs = app(&me, &my_seed, "reach-voice");
        gs.chat.dm_store.as_mut().unwrap().record_pass_sent(&friend, SentPass { serial: "cd".repeat(16), may: "give,invite,message,voice_message".into(), at: 0 });
        let att = crate::net::dm_pq::DmAttachment {
            url: "/uploads/v.bin".into(),
            k: "k".into(),
            n: "n".into(),
            name: crate::net::dm_pq::VOICE_FILE_NAME.into(),
            mime: crate::net::dm_pq::VOICE_MIME.into(),
            size: 4_000,
        };
        let voice = crate::net::dm_pq::build_voice_marker(&att, 2_500);
        let set = |gs: &mut GuiState, message: Audience, voice_message: Audience| {
            gs.chat.dm_store.as_mut().unwrap().set_reach_settings(ReachSettings { message, voice_message, ..Default::default() });
        };

        set(&mut gs, Audience::Friends, Audience::Nobody);
        assert!(!crate::engine::dm::ingest_dm(&mut gs, &inner(&friend, &me, &voice)), "a friend's voice message under Nobody is not stored");
        assert!(gs.chat.dm_store.as_ref().unwrap().requests().is_empty(), "and a friend is never listed as a request for it");
        assert!(crate::engine::dm::ingest_dm(&mut gs, &inner(&friend, &me, "typed words")), "their typed words still come in");

        set(&mut gs, Audience::Friends, Audience::Friends);
        assert!(crate::engine::dm::ingest_dm(&mut gs, &inner(&friend, &me, &voice)), "under Friends a friend's voice message comes in");
        assert!(!crate::engine::dm::ingest_dm(&mut gs, &inner(&stranger, &me, &voice)), "a stranger's does not");
        assert_eq!(gs.chat.dm_store.as_ref().unwrap().requests().len(), 1, "and the stranger is listed, name only");
        assert!(gs.chat.dm_store.as_ref().unwrap().conversation(&stranger).is_empty(), "with nothing of theirs stored");

        let (_o, other) = identity(98);
        set(&mut gs, Audience::Anyone, Audience::Friends);
        assert!(!crate::engine::dm::ingest_dm(&mut gs, &inner(&other, &me, &voice)), "messages from anyone, voice from friends: refused");
        assert!(gs.chat.dm_store.as_ref().unwrap().requests().iter().all(|r| r.key != other), "not listed: they can write to us already");
        assert!(crate::engine::dm::ingest_dm(&mut gs, &inner(&other, &me, "hello")), "and their typed words come in");

        let (_n, quiet) = identity(99);
        set(&mut gs, Audience::Nobody, Audience::Nobody);
        assert!(!crate::engine::dm::ingest_dm(&mut gs, &inner(&quiet, &me, &voice)));
        assert!(gs.chat.dm_store.as_ref().unwrap().requests().iter().all(|r| r.key != quiet), "under Nobody nothing is listed");

        on_frame(&mut gs, &serde_json::json!({ "type": "reach_refused", "kind": "voice_message", "to": friend }));
        assert_eq!(gs.chat.reach.refused.get(&friend), Some(&Refusal::VoiceRefused), "a refused voice message has its own notice");
        on_frame(&mut gs, &serde_json::json!({ "type": "reach_refused", "kind": "message", "to": friend }));
        assert_eq!(gs.chat.reach.refused.get(&friend), Some(&Refusal::Refused), "a refused text after it offers a contact request");
        on_frame(&mut gs, &serde_json::json!({ "type": "reach_refused", "kind": "voice_message", "to": friend }));
        assert_eq!(gs.chat.reach.refused.get(&friend), Some(&Refusal::VoiceRefused));
        gs.chat.dm_store.as_ref().unwrap().remove_file_for_test();
    }

    /// The "show as a request" rule on arrival, end to end through `ingest_dm`: under the safe
    /// defaults a stranger's DM is filed under Requests and its text is never stored; a friend's
    /// (one holding our pass) is an ordinary DM; a control message is never screened; our own
    /// self-copy is never a request; once the server says "anyone", a stranger's DM is ordinary
    /// too; under "nobody" a stranger's DM is dropped and nothing is listed. A `reach_refused` for
    /// a message marks the conversation without a notice; one for a call says nothing.
    /// Seen red 2026-10-09 with `file_if_refused`'s call taken out of `ingest_dm`: "a stranger's
    /// DM is not ingested" failed (ingest_dm returned true and stored the text).
    #[test]
    fn strangers_dms_become_requests() {
        let (my_seed, me) = identity(91);
        let (_s, stranger) = identity(92);
        let (_f, friend) = identity(93);
        let mut gs = app(&me, &my_seed, "reach-dms");
        gs.chat.dm_store.as_mut().unwrap().record_pass_sent(&friend, SentPass { serial: "ab".repeat(16), may: "give,invite,message,voice_message".into(), at: 0 });

        assert!(!crate::engine::dm::ingest_dm(&mut gs, &inner(&stranger, &me, "buy my thing")), "a stranger's DM is not ingested");
        let store = gs.chat.dm_store.as_ref().unwrap();
        assert_eq!(store.requests().len(), 1, "it is filed as a request");
        assert_eq!((store.requests()[0].key.as_str(), store.requests()[0].pass.as_str()), (stranger.as_str(), ""));
        assert!(store.conversation(&stranger).is_empty(), "and its text is not stored");
        assert_eq!(gs.shell.pending_notices.len(), 1, "with one notice");

        assert!(crate::engine::dm::ingest_dm(&mut gs, &inner(&friend, &me, "hello")), "a friend's DM is a DM");
        assert!(crate::engine::dm::ingest_dm(&mut gs, &inner(&me, &stranger, "my own self-copy")), "our own self-copy is never a request");
        assert!(!file_if_refused(&mut gs, &inner(&stranger, &me, crate::net::dm_pq::CTL_FOLLOW)), "a control message is never screened");
        assert!(!crate::engine::dm::ingest_dm(&mut gs, &inner(&stranger, &me, "again")));
        assert_eq!(gs.chat.dm_store.as_ref().unwrap().requests().len(), 1, "a repeat makes no second row");

        on_frame(&mut gs, &serde_json::json!({ "type": "reach_settings", "settings": { "message": "anyone", "voice_message": "friends", "call": "chosen", "give": "friends", "name": "friends" } }));
        assert_eq!(current(&gs).map(|s| s.message), Some(Audience::Anyone), "the server's word is kept");
        assert!(crate::engine::dm::ingest_dm(&mut gs, &inner(&stranger, &me, "second try")), "under Anyone a stranger's DM is a DM");

        on_frame(&mut gs, &serde_json::json!({ "type": "reach_settings", "settings": { "message": "nobody", "voice_message": "friends", "call": "chosen", "give": "friends", "name": "friends" } }));
        let (_o, other) = identity(94);
        assert!(!crate::engine::dm::ingest_dm(&mut gs, &inner(&other, &me, "under nobody")), "under Nobody a stranger's DM is dropped");
        assert!(gs.chat.dm_store.as_ref().unwrap().requests().iter().all(|r| r.key != other), "and nothing is listed");

        on_frame(&mut gs, &serde_json::json!({ "type": "reach_refused", "kind": "call", "to": friend }));
        assert!(gs.chat.reach.refused.is_empty(), "a refused call says nothing");
        let notices = gs.shell.pending_notices.len();
        on_frame(&mut gs, &serde_json::json!({ "type": "reach_refused", "kind": "message", "to": stranger }));
        assert_eq!(gs.chat.reach.refused.get(&stranger), Some(&crate::net::reach::Refusal::Refused), "a refused message marks the conversation");
        // A refused contact request (2026-10-10): the notice stops offering another. Seen red with
        // the `request` flag ignored: "a refused request says they are not taking requests".
        on_frame(&mut gs, &serde_json::json!({ "type": "reach_refused", "kind": "message", "to": stranger, "request": true }));
        assert_eq!(gs.chat.reach.refused.get(&stranger), Some(&crate::net::reach::Refusal::NotTakingRequests), "a refused request says they are not taking requests");
        on_frame(&mut gs, &serde_json::json!({ "type": "reach_refused", "kind": "message", "to": stranger }));
        assert_eq!(gs.chat.reach.refused.get(&stranger), Some(&crate::net::reach::Refusal::NotTakingRequests), "and a later refused message does not offer one again");
        assert_eq!(gs.shell.pending_notices.len(), notices, "with no notice of its own");
        gs.chat.dm_store.as_ref().unwrap().remove_file_for_test();
    }

    /// 10n N4, AN ECHO OF MY OWN PASS NEVER CHANGES THE CHOICE AND NEVER WITHDRAWS ANOTHER PASS (it
    /// used to set the ticks and withdraw the rest, which is how an older echo read after a newer
    /// one reversed a choice). An echo within the choice is recorded beside the pass already
    /// standing; one allowing more than the choice (calls, here) is withdrawn at once, never
    /// recorded, and the choice stays as it was. An untick of Call while the new pass cannot go out
    /// withdraws the calling pass at once.
    /// Seen red 2026-10-10 with the echo arm back in its 10m form (the ticks set from the echo's
    /// `may`, the other passes withdrawn, no `grants_beyond` arm): "an echo within the choice is
    /// recorded, and the pass standing stays" failed (the standing pass withdrawn, left [22..]).
    #[test]
    fn an_echo_never_changes_the_choice_and_is_withdrawn_when_beyond_it() {
        use crate::net::reach::FriendTicks;
        use humanity_protocol::pq_crypto::build_friend_cert;
        let (my_seed, me) = identity(95);
        let (_b, ben) = identity(96);
        let mut gs = app(&me, &my_seed, "reach-echo");
        let old = "11".repeat(16);
        gs.chat.dm_store.as_mut().unwrap().record_pass_sent(&ben, SentPass { serial: old.clone(), may: "give,invite,message,voice_message".into(), at: 0 });
        assert!(gs.chat.dm_store.as_ref().unwrap().owed_passes().is_empty(), "a default pass with no choice carries it");
        let echo_of = |serial: &str, ticks: FriendTicks| {
            let mut echo = inner(&me, &ben, crate::net::dm_pq::CTL_FRIEND_CERT);
            echo.cert = Some(build_friend_cert(my_seed.secret(), SERVER, &me, &ben, serial, &crate::net::reach::intended_may(ticks)).unwrap());
            echo.sig_b64 = serial.to_string();
            echo
        };

        let within = "22".repeat(16);
        crate::engine::dm::ingest_dm(&mut gs, &echo_of(&within, FriendTicks { message: true, call: false, give: false }));
        let store = gs.chat.dm_store.as_ref().unwrap();
        let serials = |s: &DmStore| s.passes_sent_to(&ben).iter().map(|p| p.serial.clone()).collect::<Vec<_>>();
        assert_eq!(serials(store), [old.clone(), within.clone()], "an echo within the choice is recorded, and the pass standing stays");
        assert!(store.pending_withdrawals().is_empty(), "it withdraws no other pass");

        let beyond = "33".repeat(16);
        crate::engine::dm::ingest_dm(&mut gs, &echo_of(&beyond, FriendTicks { message: true, call: true, give: true }));
        let store = gs.chat.dm_store.as_ref().unwrap();
        assert_eq!(store.ticks(&ben), FriendTicks::default(), "an echo never changes the choice");
        assert_eq!(serials(store), [old.clone(), within.clone()], "one allowing more than the choice is never recorded");
        assert_eq!(store.pending_withdrawals(), [beyond], "it is withdrawn at once");

        // Untick here with no DM key for Ben: the new pass cannot go out yet, and the passes allowing
        // messages go now.
        set_tick(&mut gs, &ben, ReachKind::Message, false);
        let store = gs.chat.dm_store.as_ref().unwrap();
        assert_eq!(store.ticks(&ben), FriendTicks { message: false, call: false, give: true });
        assert!(store.passes_sent_to(&ben).is_empty(), "taking messages away does not wait for a new pass");
        assert!(store.pending_withdrawals().contains(&old) && store.pending_withdrawals().contains(&within));
        gs.chat.dm_store.as_ref().unwrap().remove_file_for_test();
    }

    /// 10c-ii, changing a tick while the new pass cannot go out yet (no DM key for the friend
    /// here, so the sweep delivers it later): unticking Message takes the old pass back at once,
    /// because it allowed messages; ticking Give for a friend with nothing ticked keeps their
    /// only pass until the new one goes out, because it took nothing away.
    /// Seen red 2026-10-10 with `reissue_pass` still asking only whether CALLING was taken
    /// away: "unticking Message takes the old pass back at once" failed (the pass stood).
    #[test]
    fn changing_a_tick_takes_back_at_once_or_waits() {
        use crate::net::reach::{intended_may_wire, FriendTicks};
        let (my_seed, me) = identity(97);
        let (_b, ben) = identity(98);
        let (_c, cy) = identity(99);
        let mut gs = app(&me, &my_seed, "reach-ticks");
        let none = FriendTicks { message: false, call: false, give: false };
        {
            let store = gs.chat.dm_store.as_mut().unwrap();
            store.record_pass_sent(&ben, SentPass { serial: "33".repeat(16), may: intended_may_wire(FriendTicks::default()), at: 0 });
            store.set_ticks(&cy, none);
            store.record_pass_sent(&cy, SentPass { serial: "44".repeat(16), may: intended_may_wire(none), at: 0 });
        }

        set_tick(&mut gs, &ben, ReachKind::Message, false);
        let store = gs.chat.dm_store.as_ref().unwrap();
        assert_eq!(store.ticks(&ben), FriendTicks { message: false, call: false, give: true }, "the choice is kept");
        assert!(store.passes_sent_to(&ben).is_empty(), "unticking Message takes the old pass back at once");
        assert_eq!(store.pending_withdrawals(), ["33".repeat(16)], "and the withdrawal waits for the relay");
        assert_eq!(store.intended_may_wire(&ben), "give", "the pass the sweep gives them next allows gifts only");

        set_tick(&mut gs, &cy, ReachKind::Give, true);
        let store = gs.chat.dm_store.as_ref().unwrap();
        assert_eq!(store.passes_sent_to(&cy).len(), 1, "ticking Give takes nothing away: their pass stays until the new one goes out");
        assert_eq!(store.owed_passes(), vec![cy.clone()], "and the sweep re-issues it");
        assert_eq!(store.pending_withdrawals().len(), 1, "nothing more withdrawn");
        gs.chat.dm_store.as_ref().unwrap().remove_file_for_test();
    }

    /// 10c-ii: Unfollow clears the friend's choice, ours from here and ours echoed from another
    /// of our devices, so a friendship begun again starts from the defaults. (Block clears it
    /// too: engine/block.rs `block_withdraws_the_passes_and_unfollows`.)
    /// Seen red 2026-10-10 with `clear_ticks` taken out of `set_follow`: "Unfollow clears the
    /// choice" failed (Call still ticked).
    #[test]
    fn unfollow_clears_the_choice() {
        use crate::net::reach::FriendTicks;
        let (my_seed, me) = identity(87);
        let (_b, ben) = identity(88);
        let (_c, cy) = identity(89);
        let mut gs = app(&me, &my_seed, "reach-unfollow");
        let chosen = FriendTicks { message: false, call: true, give: true };
        {
            let store = gs.chat.dm_store.as_mut().unwrap();
            for peer in [&ben, &cy] {
                store.set_following(peer, true);
                store.set_follower(peer, true);
                store.set_ticks(peer, chosen);
            }
        }
        crate::engine::dm::set_follow(&mut gs, &ben, false);
        let store = gs.chat.dm_store.as_ref().unwrap();
        assert!(!store.is_following(&ben));
        assert_eq!(store.ticks(&ben), FriendTicks::default(), "Unfollow clears the choice");

        // Our unfollow of Cy, made on another device just now and echoed here (dated after the
        // choice, which it clears as of its own time, 10n).
        let mut unfollow = inner(&me, &cy, crate::net::dm_pq::CTL_UNFOLLOW);
        unfollow.ts = gs.chat.dm_store.as_ref().unwrap().choice(&cy).map_or(0, |c| c.at) + 1;
        crate::engine::dm::ingest_dm(&mut gs, &unfollow);
        let store = gs.chat.dm_store.as_ref().unwrap();
        assert!(!store.is_following(&cy));
        assert_eq!(store.ticks(&cy), FriendTicks::default(), "an Unfollow from our other device clears it too");
        gs.chat.dm_store.as_ref().unwrap().remove_file_for_test();
    }

    /// A gift (2026-12-12, pages/give_made.rs) from a stranger to someone this app's
    /// data/contributions.json names as a receiver is kept, not screened into Requests; a gift to
    /// anyone else is screened as before, so is anything else a stranger sends a receiver, and under
    /// Nobody even a gift is screened.
    /// Seen red 2026-12-12 with the gift rule taken out of `file_if_refused_in`: "a gift to a
    /// receiver is kept".
    #[test]
    fn a_gift_to_a_receiver_is_kept_and_nothing_else_is() {
        use crate::net::dm_pq::{build_given_marker, DmAttachment, Given, GIVE_AGREEMENT};
        use crate::net::reach::ReachSettings;
        let (my_seed, me) = identity(91);
        let (_s, stranger) = identity(92);
        let receiver = humanity_core::credits::load_give_setup(&humanity_core::storage::data_dir()).send_to.first().expect("data/contributions.json names a receiver").key.clone();
        let mut gs = app(&me, &my_seed, "reach-gift");
        let att = DmAttachment { url: "/uploads/g.bin".into(), k: "k".into(), n: "n".into(), name: "aquarium.tar.gz".into(), mime: "application/gzip".into(), size: 10 };
        let given = Given { agreed: GIVE_AGREEMENT.into(), title: "Live backgrounds".into(), about: String::new(), name: String::new(), blake3: "a".repeat(64) };
        let gift = build_given_marker(&att, &given);
        let store = gs.chat.dm_store.as_mut().unwrap();
        assert!(!file_if_refused_in(store, &inner(&stranger, &receiver, &gift)), "a gift to a receiver is kept");
        assert!(file_if_refused_in(store, &inner(&stranger, &receiver, "hello")), "the control: a stranger's words to a receiver are screened");
        assert!(file_if_refused_in(store, &inner(&stranger, &me, &gift)), "a gift to someone who takes none is screened");
        store.set_reach_settings(ReachSettings { message: Audience::Nobody, ..Default::default() });
        assert!(file_if_refused_in(store, &inner(&stranger, &receiver, &gift)), "nobody means nobody");
        gs.chat.dm_store.as_ref().unwrap().remove_file_for_test();
    }
}
