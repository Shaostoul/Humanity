//! Household permits travel between devices (ship homes increment 5b, lane 1A, 2026-10-12;
//! docs/design/ship-homes-increment-5b-plan.md sections 3.1 to 3.4 and 3.6, with the
//! orchestrator's amendments in its section 8, which win where they differ). The rules with no
//! socket and no app state live in src/net/household.rs; what is stored is the DM store's
//! (`permits_held`, `permits_given`); this file is the part that touches the app and the socket.
//!
//! GIVING ([`give`], the Household card's Give). A permit is minted with a fresh serial for the
//! plot this session's welcome gave me, sealed as a DM note (`[[hum:permit:v1]]` and the permit's
//! JSON, so the DM's own signature covers it) and sent to the friend with the pass THEY gave me
//! (so it rides past their "who can reach me" gate) and a random `ref`. It counts as given only
//! once the server answers `dm_put_ok` (10l, [`on_answer`]); only then does the self-copy go to my
//! own mailbox, so my other devices never list a permit the friend never got. A refusal or 30
//! seconds of silence says so on the row ([`expire`]), and no self-copy goes. These sends are
//! held in `GuiState.homes.household`, never in `pending_puts`, so they never hold up the pass sweep.
//!
//! ONE PERMIT PER FRIEND AND PLOT. When the server took a new permit (a renewal, or Give again
//! after no answer), every older permit to that friend for that plot that might still stand is
//! taken back (amendment A1). [`renew`] is Give again for the same length, counted from today.
//!
//! TAKING BACK ([`take_back`], the card's Take back; and Block). Each serial goes to the relay as
//! `cert_revoke {serial}` through the friendship passes' own resend list (the DM store's
//! `withdrawals_pending`, resent on every member list until the relay answers `cert_revoked`), and
//! the row says so at once. My other devices learn from a note to myself (the self-copy pattern):
//! `[[hum:permit:v1]]{"taken_back":[...]}`, which starts with the permit marker so the website
//! swallows it like any permit note. Block takes back every permit given to the blocked person in
//! the same step that withdraws their passes (engine/block.rs `enforce_on_store`).
//!
//! RECEIVING ([`ingest`], called by engine/dm.rs `ingest_dm` after block, choice and the controls,
//! before contact requests, the reach screen and `store.insert`; [`screens_dm_parked`] is the same
//! for a parked server's store). Every permit note is consumed, never stored or shown:
//! - mine, to a friend, echoed from my other device: listed as given, after the same check;
//! - a note to myself from my other device saying what it took back: those rows say so here;
//! - to me from a friend: kept only when `net::household::judge_arrival` says it is theirs, for me,
//!   and checks out (whether its server address is this relay's is the relay's to judge); a
//!   notice says so;
//! - from anyone else: dropped with one log line naming 12 characters of the key.
//!
//! The relay keeps no permit. Whether a held permit works now (its giver still holds the plot, and
//! has not taken it back) is the relay's `game_permit_check`, asked by the game's glue (lane 2A,
//! the second half of this file):
//! - [`session_began`] / [`session_ended`]: a welcome names my plot and every held permit is
//!   asked about afresh; leaving forgets what the relay said, never a send on its way;
//! - [`tick`] / [`on_status`]: the checks and their answers (engine/shared_build.rs routes both);
//! - [`live_permit`] and [`bring_things_home`]: a home I share with a friend (docs/design/joined-homes.md, section 5;
//!   waking there is engine/wake.rs), and what I built there when that ends;
//! - [`plot_permit`]: what the build gate reads (engine/shared_build.rs `gate`);
//! - the plots this game may walk into (`open_for` / `apply_open`, `ShipStructure::open`) and what
//!   the dev IPC reports (`probe_json`) are engine/household_world.rs: they work on the running
//!   world, and this file is the GUI crate's (the crate split's rung 0, part B, 2026-10-31).
//!
//! WHO MAY COME IN WITHOUT A PERMIT (docs/design/who-may-come-in.md, rung 2): nobody, my friends or everybody
//! ([`let_in`]; the server keeps it, and says it in its `game_home`). The other way round, which homes let me in: those
//! open to everybody come with the welcome and with `game_open_homes` ([`heard_open_homes`]); my friends' I ask about
//! with the friendship passes they gave me ([`ask_friends`], [`heard_friends_homes`]).
//!
//! The protected setup (net/protected.rs `permit_allowed`) refuses Give and Renew outright while it
//! is on: a permit lets someone into the home. So it refuses to open the home to friends or everybody, and shuts one
//! that is ([`shut_if_protected`]). Take back is never refused.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use humanity_core::i18n;
use humanity_core::person::Person;
use humanity_protocol::home_seal::MOST_PEOPLE;
use humanity_protocol::strict_json::canonical_b64;
use crate::gui::GuiState;
use crate::net::dm_pq::{DmInner, CTL_PERMIT};
use crate::net::dm_store::DmStore;
use crate::net::household::{self as hh, Arrival, GivenPermit, GivenState, HeldPermit, Kept, PermitPut, Verdict};
use crate::net::open_rooms::Seen;
use crate::net::put_answers::{Answer, ANSWER_WAIT};
use crate::relay::storage::plot_owner_id;
use humanity_ship::home_cells::address_words;
use humanity_core::build_permission::{HomeGuests, Permit, PermitMay, Why, PERMIT_MAX_DAYS};

/// Seconds in a day.
const DAY: u64 = 86_400;

/// At most this many taken-back rows ride in one note to myself (each names the friend's key, about
/// 4 KB, so a note stays far under the relay's envelope limit).
const ROWS_PER_NOTE: usize = 4;

// ── The words ───────────────────────────────────────────────────────────────────────────────────
// Plain words only: never certificate, signature, key, token, revoke or verify (plan 3.9).

/// Give and Take back while the identity is locked.
pub fn locked() -> &'static str {
    i18n::t("household.act_locked")
}
/// Give while not connected.
pub fn not_connected() -> &'static str {
    i18n::t("household.give_offline")
}
/// Give before the server said who it is (its `identify_challenge`; not seen in practice).
pub fn no_server_yet() -> &'static str {
    i18n::t("household.no_server_yet")
}
/// Give before this session's welcome named my plot, or as a guest.
pub fn no_plot() -> &'static str {
    i18n::t("household.no_plot_yet")
}
/// Give for a length outside 1 to 90 days.
pub fn bad_length() -> &'static str {
    i18n::t("household.bad_length")
}
/// The permit could not be made or sealed (no randomness, a malformed plot id).
pub fn not_made() -> &'static str {
    i18n::t("household.not_made")
}
/// Give and Renew while the protected setup is on (net/protected.rs `permit_allowed`): refused
/// outright, the PIN does not let it through.
pub fn protected() -> &'static str {
    i18n::t("household.protected")
}

fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// Unix seconds now: the clock permits are judged by (here and engine/household_world.rs).
pub(crate) fn now_s() -> u64 {
    now_ms() / 1000
}

/// The first 12 characters of a key, for a log line (never the whole key).
fn key12(key: &str) -> &str {
    humanity_core::text::prefix(&key, 12)
}

/// How many days a permit given at `at_ms` and running out at `expiry` was given for: what Renew
/// gives again (plan 3.3), 1 to 90.
pub fn length_days(g: &GivenPermit) -> u64 {
    let secs = g.expiry.saturating_sub(g.at / 1000);
    ((secs + DAY / 2) / DAY).clamp(1, PERMIT_MAX_DAYS)
}

/// Whole days left before `expiry` at `now_s`, counting a part day as one ("29 days left").
pub fn days_left(expiry: u64, now_s: u64) -> u64 {
    expiry.saturating_sub(now_s).div_ceil(DAY)
}

/// Save `store` after dropping permits that ended more than the kept days ago (plan 3.2: "on every
/// save that touches permits"). The kept days are data (data/ship/household.ron).
fn save_pruned(store: &mut DmStore) {
    let kept = hh::load_lengths(&humanity_core::storage::data_dir()).ended_kept_days;
    store.prune_permits(now_s(), kept);
    store.save();
}

// ── The note to myself that says what I took back ──────────────────────────────────────────────

/// One permit I took back, as the note to my other devices names it: enough for a device that
/// never saw the permit to list it as taken back.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct TakenBackRow {
    to: String,
    plot: String,
    may: PermitMay,
    serial: String,
    expiry: u64,
    at: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct TakenBackNote {
    taken_back: Vec<TakenBackRow>,
}

/// The text of the note to myself saying I took back `rows`: the permit marker, then
/// `{"taken_back":[{"to","plot","may","serial","expiry","at"},...]}`. It starts with the permit marker so
/// the website, which swallows every text that does, never shows it.
pub fn take_back_note_text(rows: &[GivenPermit]) -> String {
    let note = TakenBackNote {
        taken_back: rows
            .iter()
            .map(|g| TakenBackRow { to: g.to.clone(), plot: g.plot.clone(), may: g.may, serial: g.serial.clone(), expiry: g.expiry, at: g.at })
            .collect(),
    };
    format!("{CTL_PERMIT}{}", serde_json::to_string(&note).unwrap_or_default())
}

/// The rows a take-back note names, or None when `text` is not one (a permit, or not a note).
fn parse_take_back(text: &str) -> Option<Vec<TakenBackRow>> {
    let body = text.strip_prefix(CTL_PERMIT)?;
    if body.len() > ROWS_PER_NOTE * 2 * hh::NOTE_BODY_MAX_LEN {
        return None;
    }
    let note: TakenBackNote = serde_json::from_str(body).ok()?;
    let fits = |r: &TakenBackRow| {
        !r.to.is_empty()
            && r.to.len() <= hh::ISSUER_MAX_LEN
            && r.to.bytes().all(|b| b.is_ascii_hexdigit())
            && !r.plot.is_empty()
            && r.plot.len() <= humanity_protocol::pq_crypto::PLOT_PERMIT_FIELD_MAX_LEN
            && humanity_protocol::pq_crypto::friend_cert_serial_ok(&r.serial)
    };
    (note.taken_back.iter().all(fits) && note.taken_back.len() <= ROWS_PER_NOTE).then_some(note.taken_back)
}

// ── Receiving ──────────────────────────────────────────────────────────────────────────────────

/// Why a permit note was dropped (logged, never shown).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dropped {
    /// It does not read as a permit or a take-back note.
    Unreadable,
    /// Addressed to someone else (its signed `to` is not me).
    NotToMe,
    /// From someone who is not a friend (a mutual follow) on this server.
    NotAFriend,
    /// A friend's permit that is not kept, for this reason.
    Refused(Arrival),
    /// My own permit, echoed, that does not check out as one I gave the friend it went to.
    NotMine(Arrival),
}

/// What a permit note did to a store.
#[derive(Debug, Clone, PartialEq)]
pub enum Arrived {
    /// A friend's permit, checked and kept (`Kept::New`, `Kept::Replaced`), or one already held.
    Held(HeldPermit, Kept),
    /// My own permit to `to`, echoed from my other device, listed as given; `new` when the row is
    /// new here; `blocked` when I have blocked them since, so it was taken back at once.
    Given { to: String, plot: String, new: bool, blocked: bool },
    /// A note from my other device saying what it took back: the rows it named.
    TakenBack(usize),
    /// Dropped.
    Dropped(Dropped),
}

/// Apply one permit note (`hh::is_note(&inner.text)`) to `store`, the store of the server it came
/// by: the rules of plan 3.1 and amendment A1. `me` is my key, `now_s` my clock, `to_blocked`
/// whether I have blocked `inner.to` since it was sent, unblocked again or not (for my own echo: the
/// block ended it, as for passes). The caller saves.
pub fn take_note(store: &mut DmStore, me: &str, inner: &DmInner, now_s: u64, to_blocked: bool) -> Arrived {
    let from_me = inner.from == me;
    if from_me && inner.to == me {
        // A note to myself, so only my own devices can have written it.
        let Some(rows) = parse_take_back(&inner.text) else { return Arrived::Dropped(Dropped::Unreadable) };
        for r in &rows {
            let row = GivenPermit { to: r.to.clone(), plot: r.plot.clone(), may: r.may, serial: r.serial.clone(), expiry: r.expiry, at: r.at, state: GivenState::TakenBack };
            store.record_given(row, now_s);
        }
        return Arrived::TakenBack(rows.len());
    }
    let Some(p) = hh::parse_note(&inner.text) else { return Arrived::Dropped(Dropped::Unreadable) };
    if from_me {
        // My own permit to the friend `inner.to`, from my other device: the same check as a
        // friend's, against the friend it went to and the time it was given (the DM's signed
        // time), so a forged one is never listed as given.
        if let Err(why) = hh::judge_arrival(&p, me, &plot_owner_id(&inner.to), inner.ts / 1000) {
            return Arrived::Dropped(Dropped::NotMine(why));
        }
        let row = GivenPermit { to: inner.to.clone(), plot: p.plot.clone(), may: p.may, serial: p.serial.clone(), expiry: p.expiry, at: inner.ts, state: GivenState::Taken };
        let new = store.record_given(row, now_s);
        if to_blocked {
            store.take_back_permits(&inner.to, |g| g.serial != p.serial);
        }
        return Arrived::Given { to: inner.to.clone(), plot: p.plot, new, blocked: to_blocked };
    }
    if inner.to != me {
        return Arrived::Dropped(Dropped::NotToMe);
    }
    if !store.is_friend(&inner.from) {
        return Arrived::Dropped(Dropped::NotAFriend);
    }
    if let Err(why) = hh::judge_arrival(&p, &inner.from, &plot_owner_id(me), now_s) {
        return Arrived::Dropped(Dropped::Refused(why));
    }
    let held = HeldPermit { from: inner.from.clone(), permit: p, at: inner.ts };
    let kept = store.keep_permit(held.clone());
    Arrived::Held(held, kept)
}

fn log_dropped(inner: &DmInner, why: Dropped) {
    log::info!("Household: a permit note from {}… was dropped ({why:?}); nothing kept or shown", key12(&inner.from));
}

/// A verified DM (engine/dm.rs `ingest_dm`, after block, choice and the controls): a permit note is
/// acted on here and never stored, listed or shown. True when it was one (every case, a dropped
/// one too, so a malformed note is never shown as a message).
pub fn ingest(gs: &mut GuiState, inner: &DmInner) -> bool {
    if !hh::is_note(&inner.text) {
        return false;
    }
    let me = gs.profile.profile_public_key.clone();
    let to_blocked = crate::engine::block::blocked_since(gs, &inner.to, inner.ts);
    let Some(store) = gs.chat.dm_store.as_mut() else { return true };
    let arrived = take_note(store, &me, inner, now_s(), to_blocked);
    match &arrived {
        Arrived::Dropped(why) => {
            log_dropped(inner, *why);
            return true;
        }
        Arrived::Held(_, Kept::Unchanged) | Arrived::TakenBack(0) => return true,
        _ => save_pruned(store),
    }
    match arrived {
        Arrived::Held(h, _) => {
            let name = crate::engine::dm::dm_display_name(gs, &h.from);
            let words = match h.permit.may {
                PermitMay::ComeIn => "household.came",
                PermitMay::Build => "household.came_build",
                PermitMay::Live => "household.came_live",
            };
            gs.shell.pending_notices.push(i18n::tf(
                words,
                &[("name", &name), ("plot", &address_words(&h.permit.plot)), ("date", &hh::date_words(h.permit.expiry))],
            ));
            follow_their_move(gs, &h);
            // Ask the server about it at once when in the shared world (plan 3.4, lane 2A's checks).
            gs.homes.household.next_check_at = 0.0;
        }
        Arrived::Given { to, blocked: true, .. } => {
            log::info!("Household: my other device gave {}… a permit that a block has ended; taken back", key12(&to));
            crate::engine::dm::send_pending_withdrawals(gs);
        }
        _ => {}
    }
    true
}

/// [`ingest`] on a parked server's store (engine/bg_connections.rs `bg_screen`): the permit is kept
/// in, listed as given in, or taken back in THAT server's store, with no notice and nothing sent
/// (a withdrawal it queues goes when that server is the active one). True when the DM was a
/// permit note (taken; the caller saves and stores nothing as a message).
pub fn screens_dm_parked(gs: &mut GuiState, store: &mut DmStore, inner: &DmInner) -> bool {
    if !hh::is_note(&inner.text) {
        return false;
    }
    let to_blocked = crate::engine::block::blocked_since(gs, &inner.to, inner.ts);
    if let Arrived::Dropped(why) = take_note(store, &gs.profile.profile_public_key.clone(), inner, now_s(), to_blocked) {
        log_dropped(inner, why);
    }
    true
}

// ── Giving ─────────────────────────────────────────────────────────────────────────────────────

/// Give `peer` a household permit to do `may` on my plot on this server for `days` days (the card's Give).
/// Err with the sentence the card shows when it cannot go now (plan 3.3). Ok once it is on its way:
/// it counts as given only on the server's `dm_put_ok` ([`on_answer`]).
pub fn give(gs: &mut GuiState, peer: &str, may: PermitMay, days: u64) -> Result<(), String> {
    if !gs.chat.protected.setup.permit_allowed() {
        return Err(protected().into());
    }
    let expiry = now_s() + days.saturating_mul(DAY);
    give_until(gs, peer, may, days, expiry)
}

/// [`give`] with its end date worked out: `days` is the length (checked and remembered for Renew),
/// `expiry` when it runs out.
fn give_until(gs: &mut GuiState, peer: &str, may: PermitMay, days: u64, expiry: u64) -> Result<(), String> {
    let name = crate::engine::dm::dm_display_name(gs, peer);
    if gs.identity.identity_keys.is_none() || gs.profile.profile_public_key.is_empty() {
        return Err(locked().into());
    }
    if !gs.chat.ws_client.as_ref().is_some_and(|c| c.is_connected()) || !crate::engine::dm::ensure_dm_store(gs) {
        return Err(not_connected().into());
    }
    // The permit names the address this app opened (C8, engine/dm.rs `pass_audience`), given once
    // the server has signed this app in and said who it is (a changed identity voids permits).
    if gs.chat.dm_store.as_ref().and_then(|s| s.pass_server()).is_none() {
        return Err(no_server_yet().into());
    }
    let Some(aud) = crate::engine::dm::pass_audience(gs) else { return Err(no_server_yet().into()) };
    let Some(plot) = gs.homes.household.my_plot.clone() else { return Err(no_plot().into()) };
    if crate::engine::block::is_blocked(gs, peer) {
        return Err(i18n::tf("household.you_blocked", &[("name", &name)]));
    }
    if !gs.chat.dm_store.as_ref().is_some_and(|s| s.is_friend(peer)) {
        return Err(i18n::tf("household.not_a_friend", &[("name", &name)]));
    }
    if !gs.identity.peer_kyber_keys.contains_key(peer) {
        return Err(i18n::tf("household.not_online", &[("name", &name)]));
    }
    if gs.homes.household.on_their_way.iter().any(|p| p.peer == peer) {
        return Err(i18n::tf("household.still_on_its_way", &[("name", &name)]));
    }
    if !(1..=PERMIT_MAX_DAYS).contains(&days) {
        return Err(bad_length().into());
    }
    // The note is dated after a block since lifted; the permit itself runs from today.
    let (at, now) = (crate::engine::block::date_for(gs, peer), now_s());
    let Some(keys) = gs.identity.identity_keys.clone() else { return Err(not_made().into()) };
    let Some(serial) = humanity_protocol::pq_crypto::new_friend_cert_serial() else { return Err(not_made().into()) };
    let grantee = plot_owner_id(peer);
    let sig = keys.lend_secret(crate::net::keys::Signing::Pass, |s| humanity_protocol::pq_crypto::build_plot_permit(s, &aud, &plot, &grantee, may.as_str(), &serial, expiry, now)).map_err(|e| {
        log::warn!("Household: a permit for {plot} was not made ({e:?})");
        not_made().to_string()
    })?;
    let permit = Permit { issuer: gs.profile.profile_public_key.clone(), aud, plot: plot.clone(), grantee, may, serial: serial.clone(), expiry, sig };
    // Theirs carries the pass they gave me, so it rides the friend lane past their gate; ours,
    // the self-copy, waits for the server's answer.
    let Some((mut theirs, ours)) = crate::engine::dm::control_puts_at(gs, peer, &hh::note_text(&permit), None, at) else {
        return Err(not_made().into());
    };
    let Some(reference) = crate::net::put_answers::new_ref() else { return Err(not_made().into()) };
    theirs["ref"] = serde_json::Value::String(reference.clone());
    let Some(client) = gs.chat.ws_client.as_ref().filter(|c| c.is_connected()) else { return Err(not_connected().into()) };
    client.send(&theirs.to_string());
    if let Some(store) = gs.chat.dm_store.as_mut() {
        let row = GivenPermit { to: peer.to_string(), plot: plot.clone(), may, serial: serial.clone(), expiry, at, state: GivenState::OnItsWay { reference: reference.clone() } };
        store.record_given(row, now);
        save_pruned(store);
    }
    gs.homes.household.on_their_way.push(PermitPut {
        reference,
        peer: peer.to_string(),
        plot: plot.clone(),
        serial,
        expiry,
        days,
        self_copy: ours,
        at: std::time::Instant::now(),
    });
    gs.homes.household.line = i18n::tf("household.sending_line", &[("name", &name), ("plot", &address_words(&plot)), ("date", &hh::date_words(expiry))]);
    Ok(())
}

/// Renew the permit given to `peer` (the card's Renew): a new permit to do the same for the same length,
/// counted from today, with a new serial; once the server took it, the old one is taken back
/// ([`on_answer`]), so one permit per friend and plot is ever live. Refused with a sentence when
/// nothing was given to them, or when it was for a plot that is no longer mine here.
pub fn renew(gs: &mut GuiState, peer: &str) -> Result<(), String> {
    if !gs.chat.protected.setup.permit_allowed() {
        return Err(protected().into());
    }
    let name = crate::engine::dm::dm_display_name(gs, peer);
    // In a session, the latest given for THIS plot: a later row for another plot (the plot changed
    // and came back) used to make Renew refuse with nothing else offered (2026-10-12 review).
    let mine_now = gs.homes.household.my_plot.clone();
    let for_mine = |g: &&hh::GivenPermit| mine_now.as_deref().is_none_or(|m| g.plot == m);
    // Else the latest for another plot, so the refusal below can name it.
    let given = |s: &crate::net::dm_store::DmStore| -> Option<hh::GivenPermit> {
        let to_peer = || s.permits_given().iter().filter(|g| g.to == peer);
        to_peer().filter(for_mine).max_by_key(|g| g.at).or_else(|| to_peer().max_by_key(|g| g.at)).cloned()
    };
    let Some(row) = gs.chat.dm_store.as_ref().and_then(given) else {
        return Err(i18n::tf("household.none_given_yet", &[("name", &name)]));
    };
    if let Some(mine) = gs.homes.household.my_plot.as_deref() {
        if row.plot != mine {
            return Err(i18n::tf("household.renew_old_plot", &[("name", &name), ("plot", &address_words(&row.plot)), ("mine", &address_words(mine))]));
        }
    }
    let days = length_days(&row);
    let expiry = now_s() + days * DAY;
    give_until(gs, peer, row.may, days, expiry)
}

/// Let `peer`, whose permit for my plot stands, do `may` from now on instead (another of the card's three
/// picked): a new permit to the same end date. The one it replaces is taken back once
/// the server took the new one ([`on_answer`]), as a renewal's is.
pub fn change(gs: &mut GuiState, peer: &str, may: PermitMay) -> Result<(), String> {
    if !gs.chat.protected.setup.permit_allowed() {
        return Err(protected().into());
    }
    let now = now_s();
    let mine = gs.homes.household.my_plot.as_deref();
    let stands = |g: &&GivenPermit| g.to == peer && Some(g.plot.as_str()) == mine && g.state == GivenState::Taken && g.expiry > now;
    let expiry = gs.chat.dm_store.as_ref().and_then(|s| s.permits_given().iter().filter(stands).map(|g| g.expiry).max());
    let Some(expiry) = expiry else {
        return Err(i18n::tf("household.holds_none", &[("name", &crate::engine::dm::dm_display_name(gs, peer))]));
    };
    give_until(gs, peer, may, days_left(expiry, now).clamp(1, PERMIT_MAX_DAYS), expiry)
}

/// MY HOME MOVED to the plot `plot` (engine/home_address.rs): it is mine now for building and for permits, and
/// each friend whose permit still stands is given one to do the same at the new address, to the same end date (a permit
/// names its plot, so theirs opens nothing now). Some(sentence) naming those who could not be given one
/// now: the card gives it again. A person's own world has no permits.
pub(crate) fn house_moved(gs: &mut GuiState, plot: &str) -> Option<String> {
    if !gs.homes.household.welcomed {
        return None;
    }
    let old = gs.homes.household.my_plot.replace(plot.to_string())?;
    let now = now_s();
    let mut standing: std::collections::BTreeMap<String, (u64, PermitMay)> = Default::default();
    for g in gs.chat.dm_store.as_ref()?.permits_given() {
        if g.plot == old && g.state.may_stand() && g.expiry > now {
            let last = standing.entry(g.to.clone()).or_insert((g.expiry, g.may));
            if g.expiry > last.0 {
                *last = (g.expiry, g.may);
            }
        }
    }
    let allowed = gs.chat.protected.setup.permit_allowed();
    let mut left_out = Vec::new();
    for (peer, (expiry, may)) in standing {
        let days = days_left(expiry, now).clamp(1, PERMIT_MAX_DAYS);
        if !allowed || give_until(gs, &peer, may, days, expiry).is_err() {
            left_out.push(crate::engine::dm::dm_display_name(gs, &peer));
        }
    }
    (!left_out.is_empty()).then(|| i18n::tf("household.give_again_after_move", &[("names", &left_out.join(i18n::t("common.list_separator")))]))
}

// ── The server's answers ──────────────────────────────────────────────────────────────────────

/// `dm_put_ok` / `dm_put_refused` (engine/put_answer.rs `on_frame`, first): true when it answers a
/// permit's send, handled here.
/// - Taken: the row says so, the self-copy goes to my own mailbox, and every older permit to that
///   friend for that plot that might still stand is taken back (amendment A1). A permit taken back
///   while on its way stays taken back, and its self-copy never goes.
/// - Refused: the row says why; no self-copy goes (the friend never got it).
pub fn on_answer(gs: &mut GuiState, answer: &Answer) -> bool {
    let Some(i) = gs.homes.household.on_their_way.iter().position(|p| p.reference == answer.reference()) else { return false };
    let put = gs.homes.household.on_their_way.remove(i);
    let name = crate::engine::dm::dm_display_name(gs, &put.peer);
    let Some(store) = gs.chat.dm_store.as_mut() else { return true };
    match answer {
        Answer::Taken(_) => {
            let recorded = store.set_given_state(&put.serial, GivenState::Taken);
            save_pruned(store);
            if !recorded {
                return true; // taken back on its way (Take back, Block): nobody else hears of it
            }
            if let Some(client) = gs.chat.ws_client.as_ref().filter(|c| c.is_connected()) {
                client.send(&put.self_copy.to_string());
            }
            gs.homes.household.line = i18n::tf("household.given_line", &[("name", &name), ("plot", &address_words(&put.plot)), ("date", &hh::date_words(put.expiry))]);
            let older = take_back_rows(gs, &put.peer, |g| g.serial == put.serial || g.plot != put.plot);
            if !older.is_empty() {
                tell_my_devices(gs, &older);
            }
            crate::engine::dm::send_pending_withdrawals(gs);
        }
        Answer::Refused(_, reason) => {
            store.set_given_state(&put.serial, GivenState::Refused { reason: reason.clone() });
            save_pruned(store);
            gs.homes.household.line = refused_words(&name, reason);
        }
    }
    true
}

/// What the card says of a permit the server did not take, by its reason (plan 3.9).
pub fn refused_words(name: &str, reason: &str) -> String {
    match reason {
        "reach" => i18n::tf("household.refused_reach", &[("name", &name)]),
        "rate" => i18n::t("household.refused_rate").to_string(),
        _ => i18n::t("household.refused_other").to_string(),
    }
}

/// Permit sends that have waited [`ANSWER_WAIT`] with no answer (engine/put_answer.rs `expire`,
/// every frame): the row says unconfirmed (the friend may or may not have it), and no self-copy
/// goes.
pub fn expire(gs: &mut GuiState, now: std::time::Instant) {
    if !gs.homes.household.on_their_way.iter().any(|p| now.duration_since(p.at) >= ANSWER_WAIT) {
        return;
    }
    let (late, waiting): (Vec<PermitPut>, Vec<PermitPut>) =
        std::mem::take(&mut gs.homes.household.on_their_way).into_iter().partition(|p| now.duration_since(p.at) >= ANSWER_WAIT);
    gs.homes.household.on_their_way = waiting;
    let names: Vec<String> = late.iter().map(|p| crate::engine::dm::dm_display_name(gs, &p.peer)).collect();
    if let Some(store) = gs.chat.dm_store.as_mut() {
        for put in &late {
            store.set_given_state(&put.serial, GivenState::Unconfirmed);
        }
        save_pruned(store);
    }
    if let Some(name) = names.last() {
        gs.homes.household.line = i18n::tf("household.unconfirmed", &[("name", &name)]);
    }
}

// ── Taking back ───────────────────────────────────────────────────────────────────────────────

/// Mark taken back every permit given to `peer` that might stand and that `keep` does not keep,
/// queue their serials for the relay (the passes' resend list), and save. Returns those rows.
fn take_back_rows(gs: &mut GuiState, peer: &str, keep: impl Fn(&GivenPermit) -> bool) -> Vec<GivenPermit> {
    let Some(store) = gs.chat.dm_store.as_mut() else { return Vec::new() };
    let serials = store.take_back_permits(peer, keep);
    if serials.is_empty() {
        return Vec::new();
    }
    let rows: Vec<GivenPermit> = store.permits_given().iter().filter(|g| serials.contains(&g.serial)).cloned().collect();
    save_pruned(store);
    rows
}

/// Tell my other devices on this server that I took back `rows`: one note to myself per few rows,
/// to my own mailbox on the server I am on (permits are per server). Nothing when not connected:
/// the withdrawals themselves still wait for the next connection, and the relay's `cert_revoked`
/// then reaches every device of mine that is online.
fn tell_my_devices(gs: &GuiState, rows: &[GivenPermit]) {
    let Some(client) = gs.chat.ws_client.as_ref().filter(|c| c.is_connected()) else { return };
    for chunk in rows.chunks(ROWS_PER_NOTE) {
        if let Some((put, _id)) = crate::engine::block::note_put_text(gs, &take_back_note_text(chunk), now_ms()) {
            client.send(&put.to_string());
        }
    }
}

/// Take back every permit given to `peer` (the card's Take back, after it asked first). At once
/// and whether connected or not: each row says taken back, each serial waits among the
/// withdrawals resent to the relay until it confirms (`cert_revoke` now when connected, on every
/// member list until `cert_revoked`), and my other devices are told. A permit to them still on
/// its way is taken back with the rest and its self-copy never goes. Ok(how many), or Err with the
/// card's sentence.
pub fn take_back(gs: &mut GuiState, peer: &str) -> Result<usize, String> {
    let name = crate::engine::dm::dm_display_name(gs, peer);
    if gs.identity.identity_keys.is_none() || !crate::engine::dm::ensure_dm_store(gs) {
        return Err(locked().into());
    }
    gs.homes.household.on_their_way.retain(|p| p.peer != peer);
    let rows = take_back_rows(gs, peer, |_| false);
    if rows.is_empty() {
        return Err(i18n::tf("household.holds_none", &[("name", &name)]));
    }
    tell_my_devices(gs, &rows);
    crate::engine::dm::send_pending_withdrawals(gs);
    gs.homes.household.line = i18n::tf("household.taking_back_line", &[("name", &name)]);
    Ok(rows.len())
}

// ── What the card shows ───────────────────────────────────────────────────────────────────────

/// Where the permit for my plot given to one person stands, as the card's row says it (plan 3.9,
/// amendment A1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Standing {
    /// Nothing given (or nothing left on the lists): the lengths and Give.
    None,
    /// On its way this run: "Sending the permit...".
    Sending { expiry: u64 },
    /// The server took it and it has not run out: they may do `may` until `expiry`; Renew gives `days` again.
    Stands { may: PermitMay, expiry: u64, days: u64 },
    /// No answer came: the friend may or may not have it ("Give it again to be sure").
    Unconfirmed { expiry: u64 },
    /// The server did not take it, for `reason` (`reach`, `rate`, ...).
    Refused { reason: String },
    /// It ran out.
    RanOut { expiry: u64 },
    /// Taken back, and the server has not confirmed it yet: "Taking it back...".
    TakingBack { expiry: u64 },
    /// Taken back and confirmed.
    TakenBack { expiry: u64 },
}

/// The [`Standing`] of the permits `rows` (all given to one person, for one plot), at `now_s`:
/// one on its way this run first, then the latest-ending one the server took, then one never
/// answered, then whatever the latest given says. `pending` is the DM store's withdrawals the relay
/// has not confirmed.
pub fn standing(household: &hh::Household, rows: &[&GivenPermit], pending: &[String], now_s: u64) -> Standing {
    let state = |g: &GivenPermit| household.given_state(g);
    if let Some(g) = rows.iter().filter(|g| matches!(state(g), GivenState::OnItsWay { .. })).max_by_key(|g| g.at) {
        return Standing::Sending { expiry: g.expiry };
    }
    if let Some(g) = rows.iter().filter(|g| g.state == GivenState::Taken && g.expiry > now_s).max_by_key(|g| g.expiry) {
        return Standing::Stands { may: g.may, expiry: g.expiry, days: length_days(g) };
    }
    if let Some(g) = rows.iter().filter(|g| state(g) == GivenState::Unconfirmed && g.expiry > now_s).max_by_key(|g| g.at) {
        return Standing::Unconfirmed { expiry: g.expiry };
    }
    let Some(g) = rows.iter().max_by_key(|g| g.at) else { return Standing::None };
    match state(g) {
        GivenState::Refused { reason } => Standing::Refused { reason },
        GivenState::TakenBack if pending.contains(&g.serial) => Standing::TakingBack { expiry: g.expiry },
        GivenState::TakenBack => Standing::TakenBack { expiry: g.expiry },
        _ => Standing::RanOut { expiry: g.expiry },
    }
}

/// One person on the card's "Your plot" list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FriendRow {
    pub key: String,
    /// Their name as the chat shows it (`dm_display_name`).
    pub name: String,
    /// A friend here now (a mutual follow): only friends can be given a permit or a renewal.
    pub friend: bool,
    /// Someone I blocked.
    pub blocked: bool,
    /// Their DM key is known this run, so a permit can be sealed for them.
    pub sealable: bool,
    /// The permit for my plot this session (any plot before the welcome names one).
    pub permit: Standing,
    /// Permits that might still stand for plots that are no longer mine here: (plot, expiry).
    pub other_plots: Vec<(String, u64)>,
}

/// The card's "Your plot" rows (plan 3.9): every friend on this server (mutual follows in the DM
/// store, so offline friends too), and anyone else I gave a permit to that is still listed (an old
/// friend, someone blocked), sorted by name.
pub fn friends(gs: &GuiState) -> Vec<FriendRow> {
    let Some(store) = gs.chat.dm_store.as_ref() else { return Vec::new() };
    let now = now_s();
    let my_plot = gs.homes.household.my_plot.as_deref();
    let mut keys: BTreeSet<String> = store.following().iter().filter(|k| store.is_follower(k)).cloned().collect();
    keys.extend(store.permits_given().iter().map(|g| g.to.clone()));
    let mut rows: Vec<FriendRow> = keys
        .into_iter()
        .map(|key| {
            let given: Vec<&GivenPermit> = store.permits_given().iter().filter(|g| g.to == key).collect();
            let for_mine: Vec<&GivenPermit> = given.iter().filter(|g| my_plot.is_none_or(|p| g.plot == p)).copied().collect();
            let other_plots = given
                .iter()
                .filter(|g| my_plot.is_some_and(|p| g.plot != p) && gs.homes.household.given_state(g).may_stand() && g.expiry > now)
                .map(|g| (g.plot.clone(), g.expiry))
                .collect();
            FriendRow {
                name: crate::engine::dm::dm_display_name(gs, &key),
                friend: store.is_friend(&key),
                blocked: crate::engine::block::is_blocked(gs, &key),
                sealable: gs.identity.peer_kyber_keys.contains_key(&key),
                permit: standing(&gs.homes.household, &for_mine, store.pending_withdrawals(), now),
                other_plots,
                key,
            }
        })
        .collect();
    rows.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then_with(|| a.key.cmp(&b.key)));
    rows
}

/// One permit on the card's "Homes you may walk into" list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldRow {
    /// The giver's key and name.
    pub from: String,
    pub name: String,
    pub plot: String,
    /// What it lets me do there.
    pub may: PermitMay,
    pub expiry: u64,
    /// It has run out by my clock.
    pub ran_out: bool,
    /// What the relay said of it this session, if it was asked.
    pub verdict: Option<Verdict>,
}

/// The card's "Homes you may walk into" rows: each permit held on this server, by giver name then
/// plot, but for one that a later one from the same person replaced (`net::household::keep_held` keeps such a one for what
/// was built with it). Whether its plot is on this ship is the card's question (it has the ship).
pub fn held_rows(gs: &GuiState) -> Vec<HeldRow> {
    let Some(store) = gs.chat.dm_store.as_ref() else { return Vec::new() };
    let now = now_s();
    let all = store.permits_held();
    let replaced = |h: &HeldPermit| all.iter().any(|o| o.from == h.from && o.permit.plot == h.permit.plot && o.at > h.at);
    let mut rows: Vec<HeldRow> = all
        .iter()
        .filter(|h| !replaced(h))
        .map(|h| HeldRow {
            from: h.from.clone(),
            name: crate::engine::dm::dm_display_name(gs, &h.from),
            plot: h.permit.plot.clone(),
            may: h.permit.may,
            expiry: h.permit.expiry,
            ran_out: h.permit.expiry <= now,
            verdict: gs.homes.household.verdict(h),
        })
        .collect();
    rows.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then_with(|| a.plot.cmp(&b.plot)));
    rows
}

/// The permit to show with a build on, or a take-down of my own piece on, `plot` (lane 2A's
/// `send_next`): the held permit for that plot that has not run out, one the relay said works this
/// session first, then one to build, then the latest-ending. None when I hold none.
pub fn permit_for(gs: &GuiState, plot: &str) -> Option<Permit> {
    permit_for_at(gs, plot, now_s())
}

fn permit_for_at(gs: &GuiState, plot: &str, now_s: u64) -> Option<Permit> {
    held_for_at(gs, plot, now_s, PermitMay::ComeIn).map(|h| h.permit.clone())
}

/// [`permit_for`] as the held permit, so a build's refusal can be filed against the permit it
/// carried (engine/shared_build.rs `send_next`, plan 3.4 item 3).
pub(crate) fn held_for<'a>(gs: &'a GuiState, plot: &str) -> Option<&'a HeldPermit> {
    held_for_at(gs, plot, now_s(), PermitMay::ComeIn)
}

/// The held permit that lets me do `may` on `plot`.
fn held_for_at<'a>(gs: &'a GuiState, plot: &str, now_s: u64, may: PermitMay) -> Option<&'a HeldPermit> {
    let store = gs.chat.dm_store.as_ref()?;
    store
        .permits_held()
        .iter()
        .filter(|h| h.permit.plot == plot && h.permit.may >= may && h.permit.expiry > now_s)
        .max_by_key(|h| (gs.homes.household.verdict(h) == Some(Verdict::Works), h.permit.may, h.permit.expiry))
}

// ── A home I share (docs/design/joined-homes.md, section 5) ─────────────────────────────────────

/// The permit by which I live in the home on `plot`: the one held that says so and has not run out, one the server said
/// works this session first. Before the welcome that is only what this device knows: the server judges it.
pub(crate) fn live_permit<'a>(gs: &'a GuiState, plot: &str) -> Option<&'a HeldPermit> {
    held_for_at(gs, plot, now_s(), PermitMay::Live)
}

/// Whoever shares their home with me has moved house and gave me a permit for its new address: when I wake at the old one,
/// I wake there from now on.
fn follow_their_move(gs: &mut GuiState, new: &HeldPermit) {
    let Some(store) = gs.chat.dm_store.as_ref().filter(|_| new.permit.may >= PermitMay::Live) else { return };
    let lived_at = |plot: &str| store.permits_held().iter().any(|h| h.from == new.from && h.permit.plot == plot && h.permit.may >= PermitMay::Live);
    if gs.homes.wake.usual.as_deref().is_some_and(|usual| usual != new.permit.plot && lived_at(usual)) {
        gs.homes.wake.choose = Some(Some(new.permit.plot.clone()));
    }
}

/// How long after coming into the world the first look for a home shared no more is, and how long after it the next, seconds:
/// a renewed permit that waited in the mailbox is read by then, and the one it replaced, which was taken back, is gone.
const THINGS_EVERY_S: f64 = 60.0;

/// The permit to live somewhere that has ended, so that what I built there comes home: it ran out or was taken back, and
/// whoever gave it has given me no other that lets me build at theirs. One whose giver moved house or lost it says
/// nothing of the kind: for that one there is the card's button ([`move_out`]).
fn things_to_bring_home<'a>(household: &hh::Household, held: &'a [HeldPermit], now_s: u64) -> Option<&'a HeldPermit> {
    let ended = |h: &HeldPermit| {
        h.permit.expiry <= now_s || matches!(household.verdict(h), Some(Verdict::Refused(Why::PermitExpired | Why::PermitWithdrawn)))
    };
    let still = |h: &HeldPermit| held.iter().any(|o| o.from == h.from && o.permit.may >= PermitMay::Build && !ended(o));
    held.iter().find(|h| h.permit.may >= PermitMay::Live && ended(h) && !household.things_asked.contains(&h.permit.serial) && !still(h))
}

/// Once a frame while in the shared world and welcomed: when a home I shared is shared no more, the server is asked, once
/// a session for each, for what I built there (the answer: engine/shared_build.rs `things_came_home`).
pub(crate) fn bring_things_home(gs: &mut GuiState, now: f64, outbox: &mut Vec<String>) {
    let next = *gs.homes.household.things_next_at.get_or_insert(now + THINGS_EVERY_S);
    if now < next {
        return;
    }
    gs.homes.household.things_next_at = Some(now + THINGS_EVERY_S);
    let Some(store) = gs.chat.dm_store.as_ref() else { return };
    if let Some(h) = things_to_bring_home(&gs.homes.household, store.permits_held(), now_s()).cloned() {
        outbox.push(things_home(gs, &h).to_string());
    }
}

/// The wish for what I built at the home that `h` let me live in; from now on I wake at my own home, not there.
fn things_home(gs: &mut GuiState, h: &HeldPermit) -> serde_json::Value {
    gs.homes.household.things_asked.insert(h.permit.serial.clone());
    if gs.homes.wake.usual.as_ref() == Some(&h.permit.plot) {
        gs.homes.wake.choose = Some(None);
    }
    serde_json::json!({ "type": humanity_ship::starts::THINGS_HOME, "permit": h.permit })
}

/// I live no more in the home on `plot` that `from` shares with me (the card's button): my things come home. The permit
/// stands: I may still walk in.
pub fn move_out(gs: &mut GuiState, from: &str, plot: &str) -> Result<(), String> {
    let lived = |h: &&HeldPermit| h.from == from && h.permit.plot == plot && h.permit.may >= PermitMay::Live;
    let held = gs.chat.dm_store.as_ref().and_then(|s| s.permits_held().iter().filter(lived).max_by_key(|h| h.at)).cloned();
    let Some(held) = held else { return Ok(()) };
    let wish = things_home(gs, &held);
    if let Err(sentence) = ask_server(gs, wish) {
        gs.homes.household.things_asked.remove(&held.permit.serial);
        return Err(sentence);
    }
    gs.homes.household.line = i18n::tf("household.things_coming", &[("plot", &address_words(plot))]);
    Ok(())
}

// ── This session in the shared world (lane 2A, the game's glue) ───────────────────────────────
//
// WHEN A HELD PERMIT IS ASKED ABOUT (plan 3.4 and 3.5). Only while the game is in a server's shared
// world and welcomed (engine/shared_build.rs `tick_core` calls [`tick`]): every permit held for a
// neighbour's plot of this ship, not run out, right after each welcome ([`session_began`]); again
// `RECHECK_S` after its last answer; at once when a new one arrives (`ingest` sets
// `next_check_at` to 0); one unanswered for `UNANSWERED_S` is asked again, and one the relay could
// not judge (`again`) after `AGAIN_S`. One check at a time, at most one each `CHECK_GAP_S` (the
// relay turns away a second within 200 ms). A permit the relay refused for good (it ran out, it
// was taken back, it does not check out, it runs too long) is not asked about again: a renewal is
// a new permit, with a new serial, and is asked about as one.
//
// WHAT OPENS (plan 3.7, engine/household_world.rs `open_for`, run every frame by `apply_open`). A
// plot a permit lets this game into now (`Household::usable_plots`: the relay said works this session,
// not run out, a neighbour's plot of this ship) is walkable: its doors open to me. So is the plot in whose
// house the player stands, while it was walkable the frame before, so nobody is ever walled in when a
// permit stops working or the session ends. Gardens are for everybody to walk through, open or not. The walkable plot the player stands in is lit.

/// After its last answer, a permit is asked about again this many seconds later (plan 3.4). 30 s,
/// not the plan's 300 (2026-10-12 review): a permit taken back, or Block, refuses builds at once,
/// but the plot's door stayed open to walk into until the next check, up to five minutes.
pub const RECHECK_S: f64 = 30.0;
/// A check with no answer this long is asked again, seconds (plan 3.5).
pub const UNANSWERED_S: f64 = 10.0;
/// A check the relay could not judge (`again`) is asked again this many seconds later (plan 3.5).
pub const AGAIN_S: f64 = 5.0;
/// At most one check each this many seconds (shared.rs `SEND_INTERVAL_MS`; the relay's own limit
/// for permit checks is 200 ms per player).
pub const CHECK_GAP_S: f64 = humanity_systems::construction::shared::SEND_INTERVAL_MS as f64 / 1000.0;

/// The crosshair's words while a held permit for the plot aimed at is still being checked with the
/// server (plan 3.8), after "Placing Wood Wall: ".
pub fn checking_words() -> &'static str {
    i18n::t("household.build_checking")
}

/// A welcome to a server's shared world (engine/shared_build.rs `welcome`): this session's plot is
/// the welcome's `home_plot` (None for a guest), and every held permit is asked about afresh
/// (`next_check_at` 0). What the relay said in an earlier session says nothing about this one.
/// What the player may walk out of (`walkable`, `lit`) is left to engine/household_world.rs
/// `apply_open`.
pub(crate) fn session_began(gs: &mut GuiState, welcome: &serde_json::Value) {
    let plot = welcome
        .get("home_plot")
        .filter(|v| !v.is_null())
        .and_then(|hp| hp.get("id"))
        .and_then(|i| i.as_str())
        .map(str::to_string);
    // The server stood me in a home I share: it has just read that permit, and the home is open to me at once.
    let lives_in = welcome.get("lives_in").and_then(|p| p.as_str()).and_then(|p| live_permit(gs, p)).map(hh::PermitKey::of);
    let hh = &mut gs.homes.household;
    hh.my_plot = plot;
    hh.welcomed = true;
    hh.not_open = welcome.get("home_not_open").and_then(|v| v.as_bool()) == Some(true);
    forget_verdicts(hh);
    hh.verdicts.extend(lives_in.map(|key| (key, hh::Judged { verdict: Verdict::Works, at: 0.0 })));
    hh.next_check_at = 0.0;
    forget_open_homes(hh);
    hh.open_homes = plots_in(welcome, "open_homes").collect();
    hh.shown_out = plots_in(welcome, "shown_out").collect();
}

/// The session ended (left, dropped, or a new join waiting for its welcome; engine/shared_build.rs
/// `leave`): no plot of this server is mine any more, and nothing the relay said of a permit counts.
/// KEPT: the permits on their way to a friend and the card's last line (DM sends, answered on their
/// own, not this session's), and what the player may walk out of (`walkable`, `lit`), which
/// engine/household_world.rs `apply_open` lets go as they step off: so nobody is walled in on the
/// plot they stand in.
pub(crate) fn session_ended(gs: &mut GuiState) {
    let hh = &mut gs.homes.household;
    hh.my_plot = None;
    hh.welcomed = false;
    hh.not_open = false;
    forget_verdicts(hh);
    hh.next_check_at = 0.0;
    forget_open_homes(hh);
}

// ── Homes open to friends or to everybody (docs/design/who-may-come-in.md, rung 2) ─────────────────

/// The server is asked again which friends let me in this long after the last pass was shown, seconds, and longer
/// for whoever has many ([`A_PASS_S`]): a friend may open their home, shut it or move house while I am in the world.
const FRIENDS_AGAIN_S: f64 = 60.0;
/// So many seconds more for each friend: a pass is some 10 KB with whose it is, so this stays below 4 KB a second.
const A_PASS_S: f64 = 3.0;
/// Between two such questions of one round, seconds: a second over what the server asks for.
const FRIENDS_GAP_S: f64 = humanity_ship::starts::FRIENDS_ASK_EVERY_MS as f64 / 1000.0 + 1.0;

/// What the server said of the permits I hold, and what followed from it, was of a session that is over.
fn forget_verdicts(hh: &mut hh::Household) {
    hh.verdicts.clear();
    hh.usable.clear();
    hh.building.clear();
    hh.living.clear();
    hh.asked.clear();
    hh.things_asked.clear();
    hh.things_next_at = None;
}

fn forget_open_homes(hh: &mut hh::Household) {
    hh.open_homes.clear();
    hh.friends_homes.clear();
    hh.friends_passes.clear();
    hh.let_in_until.clear();
    hh.shown_out.clear();
    (hh.friends_shown, hh.friends_next_at, hh.near) = (0, 0.0, None);
}

/// The plots listed under `key` in a message.
fn plots_in<'a>(v: &'a serde_json::Value, key: &str) -> impl Iterator<Item = String> + 'a {
    v.get(key).and_then(|l| l.as_array()).into_iter().flatten().filter_map(|p| p.as_str()).map(str::to_string)
}

/// May anybody but me come into my home here without knocking: friends or everybody, as the server keeps it, or somebody I gave a permit for it?
pub fn somebody_may_come_in(gs: &GuiState) -> bool {
    let Some(home) = gs.homes.home_answer.as_ref() else { return false };
    let given = |plot: &str| gs.chat.dm_store.as_ref().is_some_and(|s| s.permits_given().iter().any(|g| g.plot == plot && gs.homes.household.given_state(g).may_stand()));
    home.guests.is_some_and(|who| who != HomeGuests::Nobody) || home.plot.as_ref().is_some_and(|p| given(&p.id))
}

/// Did I open my home here to `who`, or to more, on this computer? The server says who may come in, and its word alone sends nobody my
/// rooms (engine/open_rooms.rs): without mine a server could have them by saying that my home is open to everybody.
pub fn i_chose(gs: &GuiState, who: HomeGuests) -> bool {
    gs.chat.dm_store.as_ref().is_some_and(|store| who <= store.home_open_to())
}

/// Who may see the copy of my home on `plot`, whose door is open to `who`: nobody at all on an app that is set up to protect a person. None:
/// there are some, and no key card of theirs has come yet.
pub fn seen_by(gs: &GuiState, plot: &str, who: HomeGuests, now_s: u64) -> Option<Seen> {
    if !gs.chat.protected.setup.home_copy_allowed() {
        return Some(Seen::ByNobody);
    }
    if who == HomeGuests::Everybody {
        return Some(Seen::ByEverybody);
    }
    let store = gs.chat.dm_store.as_ref()?;
    // Whoever holds a permit first: when there are more people than one copy may be sealed to, the last are left out.
    let mut people: Vec<&String> = Vec::new();
    let holds = |g: &&GivenPermit| g.plot == plot && g.expiry > now_s && gs.homes.household.given_state(g).may_stand();
    let mut holders: Vec<&String> = store.permits_given().iter().filter(holds).map(|g| &g.to).collect();
    let mut friends: Vec<&String> = match who {
        HomeGuests::Friends => store.holders_of_my_passes().collect(),
        _ => Vec::new(),
    };
    holders.sort();
    friends.sort();
    for key in holders.into_iter().chain(friends) {
        if !people.contains(&key) && !crate::engine::block::is_blocked(gs, key) {
            people.push(key);
        }
    }
    if people.is_empty() {
        return Some(Seen::ByNobody);
    }
    let card = |key: &String| canonical_b64(gs.identity.peer_kyber_keys.get(key)?);
    let keys: Vec<Vec<u8>> = people.into_iter().filter_map(card).take(MOST_PEOPLE).collect();
    let me = gs.identity.identity_keys.clone().filter(|_| !keys.is_empty())?;
    Some(Seen::By { keys, me })
}

/// Open my home here to `who`, or shut it (the Household card). The server keeps it and answers with `game_home`,
/// which says who may come in now; that I chose it is kept here ([`i_chose`]). Err with the sentence to show when it cannot be asked.
pub fn let_in(gs: &mut GuiState, who: HomeGuests) -> Result<(), String> {
    if who != HomeGuests::Nobody && !gs.chat.protected.setup.permit_allowed() {
        return Err(protected().to_string());
    }
    ask_server(gs, serde_json::json!({ "type": humanity_ship::starts::HOME_GUESTS, "who": who.as_str() }))?;
    if let Some(store) = gs.chat.dm_store.as_mut() {
        store.open_home_to(who);
    }
    Ok(())
}

/// Send the server a wish of mine about my home. Err with the sentence to show when it cannot be reached.
fn ask_server(gs: &GuiState, wish: serde_json::Value) -> Result<(), String> {
    let ws = gs.chat.ws_client.as_ref().filter(|w| w.is_connected() && gs.chat.ws_identified);
    ws.ok_or_else(|| not_connected().to_string())?.send(&wish.to_string());
    Ok(())
}

/// Ask who is in my home now (`game_in_my_home`; the answer: [`heard_in_my_home`]).
pub fn who_is_in(gs: &GuiState) -> Result<(), String> {
    ask_server(gs, serde_json::json!({ "type": humanity_ship::starts::IN_MY_HOME }))
}

/// Show `who` (their key) out of my home for a day, or let them come again (docs/design/who-may-come-in.md, section 6).
pub fn show_out(gs: &GuiState, who: &str, out: bool) -> Result<(), String> {
    ask_server(gs, serde_json::json!({ "type": humanity_ship::starts::SHOW_OUT, "who": who, "out": out }))
}

/// Who is in my home now, as the server says.
pub(crate) fn heard_in_my_home(gs: &mut GuiState, v: &serde_json::Value) {
    let people: Vec<Person> = serde_json::from_value(v["people"].clone()).unwrap_or_default();
    gs.homes.door.inside = people.into_iter().filter(|p| !p.who.is_empty()).collect();
}

/// I was shown out of a home, or may come there again.
pub(crate) fn heard_shown_out(gs: &mut GuiState, v: &serde_json::Value) {
    let hh = &mut gs.homes.household;
    let Some(plot) = v.get("plot").and_then(|p| p.as_str()) else { return };
    if v.get("out").and_then(|o| o.as_bool()) == Some(false) {
        hh.shown_out.remove(plot);
    } else {
        hh.let_in_until.remove(plot);
        hh.shown_out.insert(plot.to_string());
    }
}

/// The protected setup lets nobody in: a home the server does not say is shut, shuts. When the setup goes on
/// (engine/protected.rs `apply`), and with every round of [`ask_friends`], as the setup may have gone on while this
/// server was away.
pub(crate) fn shut_if_protected(gs: &mut GuiState) {
    let shut = gs.homes.home_answer.as_ref().is_some_and(|a| a.guests.is_none_or(|who| who == HomeGuests::Nobody));
    if !gs.chat.protected.setup.permit_allowed() && !shut {
        let _ = let_in(gs, HomeGuests::Nobody);
    }
}

/// The friends whose homes let friends in, by name, and the plot each home stands on.
pub fn friends_who_let_me_in(gs: &GuiState) -> Vec<(String, String)> {
    let mut rows: Vec<(String, String)> = gs.homes.household.friends_homes.iter().map(|(key, plot)| (crate::engine::dm::dm_display_name(gs, key), plot.clone())).collect();
    rows.sort_by_key(|(name, plot)| (name.to_lowercase(), plot.clone()));
    rows
}

/// `game_open_homes`: homes that everybody may come into now, and those they no longer may.
pub(crate) fn heard_open_homes(gs: &mut GuiState, v: &serde_json::Value) {
    let hh = &mut gs.homes.household;
    // Sent while I was leaving: outside the shared world no other home is open. The next welcome lists them all.
    if !hh.welcomed {
        return;
    }
    hh.open_homes.extend(plots_in(v, "open"));
    for plot in plots_in(v, "shut") {
        hh.open_homes.remove(&plot);
    }
}

/// Which of my friends' homes may I come into? Once a frame while in the shared world and welcomed: the passes my
/// friends gave me, a few at a time, right after the welcome and then every minute or so.
pub(crate) fn ask_friends(gs: &mut GuiState, now: f64, outbox: &mut Vec<String>) {
    if now < gs.homes.household.friends_next_at {
        return;
    }
    if gs.homes.household.friends_shown == 0 {
        shut_if_protected(gs);
    }
    let Some(store) = gs.chat.dm_store.as_ref() else { return };
    // Somebody I blocked in chat, who was a friend, too: only then does the server let me know which of the people round me they are, for
    // this app not to draw them (docs/design/names-in-the-world.md).
    let mut friends: Vec<(&String, &String)> = store.passes_to_me().filter(|(k, _)| store.is_friend(k) || crate::engine::block::is_blocked(gs, k)).collect();
    friends.sort();
    let shown = gs.homes.household.friends_shown;
    let mut passes = Vec::new();
    let mut whose = Vec::new();
    for (key, pass) in friends.iter().skip(shown).take(humanity_ship::starts::PASSES_AT_ONCE) {
        passes.push(serde_json::json!({ "key": key, "pass": pass }));
        if let Ok((said, _)) = humanity_protocol::pq_crypto::parse_friend_cert(pass) {
            whose.push((said.serial, key.to_string()));
        }
    }
    let (shown, all) = (shown + passes.len(), friends.len());
    let hh = &mut gs.homes.household;
    if !passes.is_empty() {
        outbox.push(serde_json::json!({ "type": humanity_ship::starts::FRIENDS_HOMES, "passes": passes }).to_string());
        hh.friends_passes.extend(whose);
    }
    (hh.friends_shown, hh.friends_next_at) = if shown < all { (shown, now + FRIENDS_GAP_S) } else { (0, now + FRIENDS_AGAIN_S.max(A_PASS_S * all as f64)) };
}

/// `game_friends_homes`: of the friends whose passes this is about (`asked`), those who let friends in, and where their
/// homes stand; sent too when one of them moves house or shuts their door.
pub(crate) fn heard_friends_homes(gs: &mut GuiState, v: &serde_json::Value) {
    let blocked: Vec<String> = gs.homes.household.friends_passes.values().filter(|k| crate::engine::block::is_blocked(gs, k)).cloned().collect();
    let hh = &mut gs.homes.household;
    for friend in plots_in(v, "asked").filter_map(|serial| hh.friends_passes.get(&serial).cloned()).collect::<Vec<_>>() {
        hh.friends_homes.remove(&friend);
    }
    for home in v.get("homes").and_then(|l| l.as_array()).into_iter().flatten() {
        let text = |k: &str| home.get(k).and_then(|v| v.as_str());
        let friend = text("serial").and_then(|serial| hh.friends_passes.get(serial)).cloned();
        if let (Some(friend), Some(plot)) = (friend.filter(|f| !blocked.contains(f)), text("plot")) {
            hh.friends_homes.insert(friend, plot.to_string());
        }
    }
}

/// A refusal no later check can change for this permit: it ran out, it was taken back, it does not
/// check out, it runs too long. (Not from the plot's holder can change: the plot may come back.)
fn refused_for_good(why: Why) -> bool {
    matches!(why, Why::PermitExpired | Why::PermitWithdrawn | Why::PermitBad | Why::PermitTooLong)
}

/// When a permit judged `judged` is next asked about (the game's clock), or None for never. Not yet
/// asked, or asked and its check let go: now.
fn due_at(judged: Option<&hh::Judged>) -> Option<f64> {
    let Some(j) = judged else { return Some(0.0) };
    match j.verdict {
        Verdict::Checking => Some(0.0),
        Verdict::Later => Some(j.at + AGAIN_S),
        Verdict::Works => Some(j.at + RECHECK_S),
        Verdict::Refused(w) if refused_for_good(w) => None,
        Verdict::Refused(_) => Some(j.at + RECHECK_S),
    }
}

/// The checks (plan 3.5), once a frame while in the shared world and welcomed: the next permit due,
/// as a `game_permit_check` into `outbox`, at most one each [`CHECK_GAP_S`] (`last_sent`, the game's
/// clock, kept by the caller). `now` is the game's clock, seconds (`SharedBuild`'s). A permit is
/// asked about only when it is for a neighbour's plot of this ship (never my own), has not run out
/// and is not being asked about already. Until the next one is due, nothing is looked at
/// (`next_check_at`).
pub(crate) fn tick(gs: &mut GuiState, now: f64, last_sent: &mut Option<f64>, outbox: &mut Vec<String>) {
    if now < gs.homes.household.next_check_at {
        return;
    }
    // A check unanswered this long was lost: its permit is due again.
    gs.homes.household.asked.retain(|_, (_, at)| now - *at < UNANSWERED_S);
    if last_sent.is_some_and(|t| now - t < CHECK_GAP_S) {
        return;
    }
    let (Some(store), Some(ship)) = (gs.chat.dm_store.as_ref(), gs.build.ship_structure.as_ref()) else { return };
    let unix = now_s();
    // Asked for the permits held, of which most people have none, not listed: there may be 16,600 homes.
    let neighbours = |plot: &str| ship.neighbour_plots().any(|p| p.id == plot);
    let house = &mut gs.homes.household;
    let asking: BTreeSet<&hh::PermitKey> = house.asked.values().map(|(k, _)| k).collect();
    let mut next: Option<(f64, &HeldPermit)> = None;
    for h in store.permits_held() {
        let plot = h.permit.plot.as_str();
        if h.permit.expiry <= unix || !neighbours(plot) || house.my_plot.as_deref() == Some(plot) {
            continue;
        }
        let key = hh::PermitKey::of(h);
        if asking.contains(&key) {
            continue;
        }
        if let Some(due) = due_at(house.verdicts.get(&key)) {
            if next.is_none_or(|(d, _)| due < d) {
                next = Some((due, h));
            }
        }
    }
    let reask = house.asked.values().map(|(_, at)| at + UNANSWERED_S).fold(f64::INFINITY, f64::min);
    match next {
        Some((due, h)) if due <= now => {
            house.last_req = house.last_req.wrapping_add(1).max(1);
            let req_id = house.last_req;
            let key = hh::PermitKey::of(h);
            let check = humanity_systems::construction::shared::ToRelay::PermitCheck { req_id, permit: h.permit.clone() };
            outbox.push(serde_json::to_string(&check).unwrap_or_default());
            house.asked.insert(req_id, (key.clone(), now));
            // A permit asked about again keeps what the relay said last until it answers, so a
            // door that is open stays open while it is asked.
            house.verdicts.entry(key).or_insert(hh::Judged { verdict: Verdict::Checking, at: now });
            *last_sent = Some(now);
        }
        other => house.next_check_at = other.map_or(f64::INFINITY, |(d, _)| d).min(reask),
    }
}

/// `game_permit_status` (engine/shared_build.rs `receive`): the relay's word on check `req_id`.
/// Works, refused with its why, or `again` (asked again after [`AGAIN_S`]). An answer to no check
/// this session asked (an earlier session's, a duplicate) changes nothing. A permit that worked and
/// now does not says so in a notice (plan 3.10); one refused from the start is shown on the card.
/// True when it answered a check of ours.
pub(crate) fn on_status(gs: &mut GuiState, req_id: u32, plot: &str, ok: bool, why: Option<Why>, again: bool, now: f64) -> bool {
    let Some((key, _)) = gs.homes.household.asked.remove(&req_id) else { return false };
    if key.plot != plot {
        log::warn!("Household: the server answered check {req_id} about plot {plot}, asked about {}", key.plot);
    }
    let held_works = gs.homes.household.verdicts.get(&key).is_some_and(|j| j.verdict == Verdict::Works);
    // `again` (the relay could not judge it yet) on a permit that works keeps it working, asked
    // again in AGAIN_S: dated so its RECHECK_S comes due then (2026-10-12 review: it used to turn
    // to Later, shutting an open door for at least 5 s).
    let (verdict, at) = if ok {
        (Verdict::Works, now)
    } else if again && held_works {
        (Verdict::Works, now - RECHECK_S + AGAIN_S)
    } else if again {
        (Verdict::Later, now)
    } else {
        (Verdict::Refused(why.unwrap_or(Why::Unknown)), now)
    };
    log::info!("Household: the server says the permit for {} is {verdict:?}", key.plot);
    let was = gs.homes.household.verdicts.insert(key.clone(), hh::Judged { verdict, at }).map(|j| j.verdict);
    gs.homes.household.next_check_at = 0.0;
    if let (Some(Verdict::Works), Verdict::Refused(w)) = (was, verdict) {
        let notice = no_longer_works(gs, &key, w);
        gs.shell.pending_notices.push(notice);
    }
    true
}

/// A build or take-down the relay refused with a `permit_*` why (engine/shared_build.rs `refused`,
/// plan 3.4 item 3): the permit it carried, `key`, is refused for that reason from now on, so its
/// plot closes as a check's refusal closes it.
pub(crate) fn refused_by_server(gs: &mut GuiState, key: hh::PermitKey, why: Why, now: f64) {
    let was = gs.homes.household.verdicts.insert(key.clone(), hh::Judged { verdict: Verdict::Refused(why), at: now }).map(|j| j.verdict);
    gs.homes.household.next_check_at = 0.0;
    if was == Some(Verdict::Works) {
        log::info!("Household: a build on {} was refused ({}); that plot closes", key.plot, why.as_str());
    }
}

/// The notice when a permit that worked stops working: "Your household permit for plot 1 Street 17 no
/// longer works: Ada took it back."
fn no_longer_works(gs: &GuiState, key: &hh::PermitKey, why: Why) -> String {
    use humanity_systems::construction::shared::{why_words, Action, Reason};
    let name = crate::engine::dm::dm_display_name(gs, &key.from);
    match why {
        Why::PermitNotFromHolder => i18n::tf("household.stopped_not_holder", &[("plot", &address_words(&key.plot)), ("name", &name)]),
        Why::PermitWithdrawn => i18n::tf("household.stopped_withdrawn", &[("plot", &address_words(&key.plot)), ("name", &name)]),
        Why::PermitExpired => i18n::tf("household.stopped_ran_out", &[("plot", &address_words(&key.plot))]),
        w => i18n::tf("household.stopped_other", &[("plot", &address_words(&key.plot)), ("why", &why_words(Action::Build, Reason::NotAllowed, Some(w)))]),
    }
}

/// What this game's permits say of building on `plot` now (the build gate, engine/shared_build.rs
/// `gate`, plan 3.8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PlotPermit {
    /// No permit held for it.
    None,
    /// A permit to build that the relay said works this session ([`Household::building`](hh::Household)).
    Usable,
    /// A permit not yet answered for, or one the relay could not judge yet.
    Checking,
    /// Every permit held for it ran out, or the relay refused it, for this reason.
    Refused(Why),
}

/// [`PlotPermit`] for `plot` from the session's state and the permits `held`, at `now_s` (Unix
/// seconds). One to build that works first; then one still being checked (or not yet asked); then, on a plot
/// whose home it may walk into, that its permit is only for that; then why the latest-ending one does not
/// work. Pure.
pub(crate) fn plot_permit(household: &hh::Household, held: &[HeldPermit], plot: &str, now_s: u64) -> PlotPermit {
    if household.building.contains(plot) {
        return PlotPermit::Usable;
    }
    let mine: Vec<&HeldPermit> = held.iter().filter(|h| h.permit.plot == plot).collect();
    if mine.is_empty() {
        return PlotPermit::None;
    }
    let asking = |h: &HeldPermit| matches!(household.verdict(h), None | Some(Verdict::Checking | Verdict::Later));
    // One known to be only for coming in need not be waited for.
    if mine.iter().any(|h| h.permit.expiry > now_s && asking(h) && h.permit.may >= PermitMay::Build) {
        return PlotPermit::Checking;
    }
    if household.usable.contains(plot) || mine.iter().any(|h| h.permit.expiry > now_s && asking(h)) {
        return PlotPermit::Refused(Why::PermitOnlyToComeIn);
    }
    let latest = mine.iter().max_by_key(|h| h.permit.expiry).copied();
    match latest.map(|h| (h.permit.expiry > now_s, household.verdict(h))) {
        Some((true, Some(Verdict::Refused(w)))) => PlotPermit::Refused(w),
        // A permit that worked and has since run out by this game's clock (the relay rules on a
        // build by its own clock; this only says so before anything is spent).
        _ => PlotPermit::Refused(Why::PermitExpired),
    }
}

#[cfg(test)]
#[path = "household_tests.rs"]
mod tests;
