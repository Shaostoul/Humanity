//! Organisations, rung 2 (docs/design/organisations.md, 2026-11-15): the desktop's half of
//! delivery, which touches the sockets. The rules (the note, who gets what, what is taken) are
//! src/gui/org_mail.rs; the logs and the deliveries waiting are kept by src/gui/orgs_store.rs
//! inside the Organisations page (`GuiState.chat.orgs_page`).
//!
//! - The page queues a delivery when this device signs a change (`OrgsPage::sign`), saved at once.
//! - [`pump`], every frame (frame_ws_poll.rs, beside the passes' pacer): while connected and once
//!   this connection's mailbox was read, each waiting delivery whose recipient has a checked key
//!   card here goes out as sealed notes, within the server's `dm_put` budget (the same pacer the
//!   friendship passes use, net/put_pacer.rs). One with no card yet asks for it
//!   (engine/key_cards.rs `want`) and waits; nothing is ever sealed to a key a server merely said.
//! - [`on_answer`]: the relay's `dm_put_ok` / `dm_put_refused` for a note. Refused for the
//!   member's "who can reach me" (`reach`) is shown on the page with the copy fallback; refused for
//!   the burst (`rate`) goes back in the queue, and so does every note on its way when the relay
//!   says this socket skipped frames ([`unanswered`], `resync`, BUG-466).
//! - [`screens_dm`]: THE arrival rule, on the server I am on (engine/dm.rs `ingest_dm`) and on a
//!   parked one (engine/bg_connections.rs `bg_screen`): an organisation note is never stored or
//!   shown as a message. It is judged (gui/org_mail.rs `judge`), merged, and the fold checks every
//!   entry; the inviter's app forwards an acceptance of its invitation and sends the new member
//!   the whole log.
//! - The organisation door (rung 0, engine/org_door.rs): each note to a member whose pass I hold
//!   carries it (`org_pass`), so it comes in whatever their message setting; the passes I owe ride
//!   in the notes; door mail arrives through `org_door::door_item`, never through chat.
//! - Answers to the organisation's events (rung 3e, `humanity_protocol::org_answers`): mine ride in
//!   the notes as `rsvp` (queued by `OrgsPage::answer`, counted in the note's bytes by `pack_step`),
//!   and a note carrying my own pass to someone carries my answers to what is not over yet
//!   ([`rsvp_for`]), so a newcomer learns them with no extra note. A taken note's answers are kept
//!   once its entries are merged, from a member of my copy or my own key only ([`take`]).
//! - The organisation's chat (rung 3g, `humanity_protocol::org_chat`): my lines ride in the notes as
//!   `say` (queued by `OrgsPage::say`, packed by bytes after the answers), and a taken note's lines
//!   are kept by the same rule as answers, never set aside; a live note's lines, announcements and
//!   events raise their notices (engine/org_chat.rs). A `door_budget` refusal puts the lines back
//!   in the queue with the rest of the note, and the composer says they wait for tomorrow.

use std::time::Instant;

use humanity_protocol::object::Object;
use humanity_protocol::org;
use humanity_protocol::org_answers::{self, Rsvp};
use humanity_protocol::org_chat::{self, Line};

use crate::gui::org_mail::{self as mail, OutItem, Take};
use crate::gui::GuiState;
use crate::net::dm_pq::DmInner;

fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// Make the page's store the unlocked identity's. False while no identity is unlocked.
pub(crate) fn ensure(gs: &mut GuiState) -> bool {
    let me = gs.profile.profile_public_key.clone();
    let keys = gs.identity.identity_keys.clone();
    gs.chat.orgs_page.ensure_store_with(&me, keys.as_ref())
}

fn connected(gs: &GuiState) -> bool {
    gs.chat.ws_client.as_ref().is_some_and(|c| c.is_connected())
}

/// The `dm_put` frames of one step of a waiting delivery (built, not sent, so a test can open them):
/// to my own mailbox for my other devices, or sealed to the recipient's checked key card with a
/// `ref` for the relay's answer. The notes were packed by bytes, the delivery's passes counted in
/// them (gui/org_mail.rs `pack_step`, D6), so a note carrying passes never grows past the limit.
/// None when it cannot be sealed yet (locked, or no card for them here).
pub(crate) fn puts_for(gs: &GuiState, item: &OutItem, notes: &[mail::StepNote], at: u64) -> Option<Vec<(serde_json::Value, Option<String>)>> {
    let mut out = Vec::new();
    for note in notes.iter().map(|n| &n.note) {
        if item.to == gs.profile.profile_public_key {
            let (mut put, _id) = crate::engine::block::note_put_text(gs, &note.text, at)?;
            crate::engine::org_door::door_of(gs, item, &mut put, false);
            out.push((put, None));
        } else {
            let (mut theirs, _ours) = crate::engine::dm::control_puts_at(gs, &item.to, &note.text, None, at)?;
            crate::engine::org_door::door_of(gs, item, &mut theirs, note.carries);
            let reference = crate::net::put_answers::new_ref()?;
            theirs["ref"] = serde_json::Value::String(reference.clone());
            out.push((theirs, Some(reference)));
        }
    }
    Some(out)
}

/// How long a note waits for the relay's answer before it goes again (D4, *An answer that never
/// comes*): the receiving app keeps an object once, so a repeat changes nothing.
const ANSWER_WAIT: std::time::Duration = std::time::Duration::from_secs(120);

/// Send what waits, within the server's budget (every frame; cheap when nothing waits).
pub(crate) fn pump(gs: &mut GuiState, now: Instant) {
    // A connection that ended takes the answers of everything on its way with it (the relay may
    // even have ended it for a frame it would not take): each goes back in the queue, passes and
    // all, to go out on the next connection (BUG-491; D4: "on reconnecting").
    if !connected(gs) {
        if !gs.chat.orgs_page.mail.sent.is_empty() && ensure(gs) {
            unanswered(gs);
        }
        gs.chat.orgs_page.flush_due(now);
        return;
    }
    // The store is opened here too (once per identity), so what waited from an earlier run goes out
    // without the page ever being opened.
    if !crate::engine::dm::mailbox_read(gs) || !ensure(gs) {
        gs.chat.orgs_page.flush_due(now);
        return;
    }
    crate::engine::org_door::tick(gs, now);
    // No answer after two minutes: back in the queue.
    let late: Vec<OutItem> = {
        let sent = &mut gs.chat.orgs_page.mail.sent;
        let (late, waiting): (Vec<_>, Vec<_>) = std::mem::take(sent).into_iter().partition(|(_, _, at)| now.saturating_duration_since(*at) >= ANSWER_WAIT);
        *sent = waiting;
        late.into_iter().map(|(_, item, _)| item).collect()
    };
    gs.chat.orgs_page.queue(late);
    gs.chat.orgs_page.flush_due(now);
    if gs.chat.orgs_page.outbox_len() == 0 {
        return;
    }
    let me = gs.profile.profile_public_key.clone();
    let burst = crate::net::put_pacer::BURST as usize;
    let mut i = 0;
    while let Some(item) = gs.chat.orgs_page.outbox_item(i) {
        if item.to != me && !gs.identity.peer_kyber_keys.contains_key(&item.to) {
            crate::engine::key_cards::want(gs, &item.to, false);
            i += 1;
            continue;
        }
        let room = (gs.chat.pass_pacer.room(now) as usize).min(burst);
        if room == 0 {
            break;
        }
        if crate::engine::org_door::waits_for_reserve(gs, &item) {
            i += 1;
            continue;
        }
        // The passes owed to its recipient join it here (minted now, forwarded ones taken off the
        // record). If it cannot be built it waits in the queue WITH them, so a failed build never
        // loses a pass (BUG-491).
        let passes = crate::engine::org_door::passes_for(gs, &item);
        let rsvp = rsvp_for(gs, &item, &passes);
        // A join's stream: the log from its position on, as this device stores it (org::merge only
        // appends); else the entries it names.
        let objects: Vec<Object> = match item.from {
            Some(from) => {
                let log = gs.chat.orgs_page.objects(&item.org);
                log[from.min(log.len())..].to_vec()
            }
            None => gs.chat.orgs_page.pick(&item.org, &item.ids),
        };
        if objects.is_empty() && passes.is_empty() && rsvp.is_empty() && item.say.is_empty() {
            gs.chat.orgs_page.take_out(i); // sent, or forgotten here since it was queued
            continue;
        }
        // One step packs only the notes the server's budget lets go now, at most a burst (the
        // relay refuses past its own burst), its passes first (BUG-513: the build packed every
        // waiting pass to send six notes).
        let step = mail::pack_step(&item.org, &objects, &passes, &rsvp, &item.say, room);
        let Some(puts) = puts_for(gs, &item, &step.notes, now_ms()) else {
            gs.chat.orgs_page.put_back(i, OutItem { passes, rsvp, ..item });
            i += 1;
            continue;
        };
        // What the step did not carry waits in this delivery, where it was: a stream moves on to the
        // first object not sent (BUG-510), the entries and passes not sent stay with it.
        let id_of = |o: &Object| o.object_id().ok().map(|h| h.to_hex());
        let more = step.objects < objects.len() || step.passes < passes.len() || step.rsvp < rsvp.len() || step.say < item.say.len();
        if more {
            let rest = OutItem {
                org: item.org.clone(),
                to: item.to.clone(),
                ids: if item.from.is_some() { Vec::new() } else { objects[step.objects..].iter().filter_map(id_of).collect() },
                passes: passes[step.passes..].to_vec(),
                from: item.from.map(|f| f + step.objects),
                rsvp: rsvp[step.rsvp..].to_vec(),
                say: item.say[step.say..].to_vec(),
            };
            gs.chat.orgs_page.put_back(i, rest);
        } else {
            gs.chat.orgs_page.take_out(i);
        }
        for ((put, reference), note) in puts.into_iter().zip(&step.notes) {
            let text = put.to_string();
            // The packer keeps every note far below this; a frame above it would make the relay
            // end the connection, so it is never sent (only one object larger than a note can be).
            if text.len() > mail::FRAME_MAX {
                log::error!("[orgs] a note of {} bytes was not sent: over the {}-byte frame limit", text.len(), mail::FRAME_MAX);
                continue;
            }
            gs.chat.pass_pacer.spend(1, now);
            if item.to == me {
                crate::engine::block::to_my_mailboxes(gs, &text);
            } else if let Some(c) = gs.chat.ws_client.as_ref() {
                c.send(&text);
                crate::engine::org_door::spent(gs, &put);
                if let Some(r) = reference {
                    // The note as sent: exactly its own entries and passes, so a refusal or a resend
                    // touches only them.
                    let sent = OutItem {
                        org: item.org.clone(),
                        to: item.to.clone(),
                        ids: objects[note.objects.clone()].iter().filter_map(id_of).collect(),
                        passes: note.passes.clone(),
                        from: None,
                        rsvp: note.rsvp.clone(),
                        say: note.say.clone(),
                    };
                    gs.chat.orgs_page.mail.sent.push((r, sent, now));
                }
            }
        }
        // At most 256 wait for answers; an older one past that goes back in the queue (never forgotten).
        let over = gs.chat.orgs_page.mail.sent.len().saturating_sub(256);
        let older: Vec<OutItem> = gs.chat.orgs_page.mail.sent.drain(..over).map(|(_, item, _)| item).collect();
        gs.chat.orgs_page.queue(older);
    }
    // Nothing is written here: the store saves what changed with its batch (`flush_due`, a 2-second
    // quiet spell or 10 s after the first change, and on close), never after every send (BUG-510:
    // a flush after each delivery rewrote the outbox with every note of a join).
}

/// The answers one delivery carries: those queued with it, and when it carries my own pass to
/// someone else (a newcomer's first, a renewal, my answer to their pass), my answers to the
/// organisation's events that are not over yet (`org_answers::coming`), so a newcomer learns them
/// from the note that brings my pass, with no extra note (the 3e row of section 8c.10).
fn rsvp_for(gs: &mut GuiState, item: &OutItem, passes: &[crate::gui::org_door::NotePass]) -> Vec<Rsvp> {
    if item.to == gs.profile.profile_public_key || !passes.iter().any(|p| p.from.is_none() && p.to.is_none()) {
        return item.rsvp.clone();
    }
    let did = humanity_protocol::did::did_for_pubkey(&hex::decode(&gs.profile.profile_public_key).unwrap_or_default());
    let zone = crate::gui::calendar_month::FrameZone::new(&crate::gui::pages::calendar::zone_offset);
    let Some(st) = gs.chat.orgs_page.state_of(&item.org).cloned() else { return item.rsvp.clone() };
    let Some(book) = gs.chat.orgs_page.answers(&item.org) else { return item.rsvp.clone() };
    let coming = org_answers::coming(&st, book, &did, now_ms() as i64, &|ms| zone.offset(ms));
    org_answers::merged(&coming, &item.rsvp)
}

/// The relay's answer to a `dm_put` (engine/put_answer.rs `on_frame`, first). True when it answered
/// an organisation note.
pub(crate) fn on_answer(gs: &mut GuiState, answer: &crate::net::put_answers::Answer) -> bool {
    use crate::net::put_answers::Answer;
    let Some(pos) = gs.chat.orgs_page.mail.sent.iter().position(|(r, _, _)| r == answer.reference()) else { return false };
    let (_, item, _) = gs.chat.orgs_page.mail.sent.remove(pos);
    let (org_id, to) = (item.org.clone(), item.to.clone());
    match answer {
        Answer::Taken(_) => {
            gs.chat.orgs_page.mail.unreachable.remove(&(org_id, to));
        }
        // What the refusal means (gui/org_mail.rs `on_refused`, D4): the day's budget (none go until
        // the relay's next day); the server's burst, or a pass of theirs that ran out by the relay's
        // day (forgotten, so the note tries the ordinary way; on its last day it still holds,
        // BUG-506); its size (dropped); and every other refusal (a pass still within its day was
        // withdrawn: they switched me off, or count me as removed; a mute; an unwritable mailbox):
        // the note does NOT go round by the ordinary way (BUG-492: a friend or an "anyone" setting
        // let it in all the same), the passes it forwarded go back on the waiting list (D4: a pass
        // leaves it only once the note carrying it is put; BUG-512: only reach did), and they are
        // listed as not reachable. My own passes wait in `given` for their resend.
        Answer::Refused(_, reason) => {
            let today = gs.chat.orgs_page.door_live.today.unwrap_or(0);
            let ran_out = gs.chat.orgs_page.door().is_some_and(|r| r.ran_out(&org_id, &to, today));
            match mail::on_refused(reason, ran_out) {
                mail::Refused::BudgetOut => {
                    crate::engine::org_door::budget_out(gs);
                    gs.chat.orgs_page.queue(vec![item]);
                }
                mail::Refused::Again => {
                    if reason == "reach" {
                        crate::engine::org_door::forget_ran_out(gs, &item);
                    } else {
                        log::info!("[orgs] the server's burst refused a change; it waits to go again");
                    }
                    gs.chat.orgs_page.queue(vec![item]);
                }
                mail::Refused::Drop => log::error!("[orgs] a note was refused for its size ({reason}) and dropped"),
                mail::Refused::PassesBack => {
                    let back: Vec<crate::gui::org_door::NotePass> = item.passes.iter().filter(|p| p.from.is_some() || p.to.is_some()).cloned().collect();
                    if !back.is_empty() {
                        let key = (org_id.clone(), to.clone());
                        gs.chat.orgs_page.door_edit(|r| {
                            let waiting = r.forward.entry(key).or_default();
                            for p in back {
                                if !waiting.contains(&p) {
                                    waiting.push(p);
                                }
                            }
                        });
                    }
                    log::info!("[orgs] the server refused a change for a member ({reason}); the page offers the text to copy");
                    gs.chat.orgs_page.mail.unreachable.insert((org_id, to));
                }
            }
        }
    }
    true
}

/// The relay said this socket skipped frames (`resync`, BUG-466, engine/put_answer.rs `unanswered_now`): an answer
/// to a note on its way may be among them, so each goes back in the queue and out again at the
/// server's pace. A member's app keeps an object once (`take`), so a note the server did store
/// changes nothing the second time.
pub(crate) fn unanswered(gs: &mut GuiState) {
    let items: Vec<OutItem> = std::mem::take(&mut gs.chat.orgs_page.mail.sent).into_iter().map(|(_, item, _)| item).collect();
    gs.chat.orgs_page.queue(items);
}

/// An opened, signature-checked DM: true when it is an organisation note (taken or not, never
/// stored, listed or shown as a message).
///
/// The door's switches and removal rows hold on THIS path too (BUG-492): a note of an organisation
/// whose door I turned off for its sender (or for everyone) is dropped, and so is one from a key
/// that lost membership in my copy, as the door's gate drops them (gui/org_door.rs `ordinary_gate`).
/// Without this, a sender the relay refused at the door went round by the ordinary path (a friend,
/// or a member whose setting is "anyone") and my copy kept updating though I had turned it off.
pub(crate) fn screens_dm(gs: &mut GuiState, inner: &DmInner) -> bool {
    if !mail::is_note(&inner.text) {
        return false;
    }
    if inner.to != gs.profile.profile_public_key {
        return true; // not to me: there is no self-copy of a note to someone else
    }
    let Some((org_id, objects)) = mail::parse_note(&inner.text) else {
        log::info!("[orgs] an organisation note did not read; dropped");
        return true;
    };
    if !ensure(gs) {
        return true;
    }
    let st = org::fold(&org_id, gs.chat.orgs_page.objects(&org_id), now_ms()).ok();
    let verdict = gs.chat.orgs_page.door().map_or(crate::gui::org_door::Gate::Take, |rec| crate::gui::org_door::ordinary_gate(rec, &gs.profile.profile_public_key, &org_id, st.as_ref(), &inner.from, now_ms()));
    match verdict {
        crate::gui::org_door::Gate::Take => {}
        crate::gui::org_door::Gate::Drop(why) => {
            log::info!("[orgs] an organisation note by the ordinary path was dropped ({why})");
            return true;
        }
        crate::gui::org_door::Gate::DropAndMark => {
            // Marked as a door note would be (the serial of my pass for them, derived): the removal
            // row is written at the next read of my rows, if none is there (D5, *Reconciling*).
            if let Some(keys) = gs.identity.identity_keys.clone() {
                let serial = crate::gui::org_door::serial(&keys, &org_id, &inner.from);
                let from = inner.from.clone();
                gs.chat.orgs_page.door_edit(|r| {
                    let m = r.marks.entry(serial).or_insert_with(|| crate::gui::org_door::Mark { org: org_id.clone(), who: from, ..Default::default() });
                    m.pending = true;
                });
            }
            log::info!("[orgs] an organisation note by the ordinary path was dropped (its sender lost membership here)");
            return true;
        }
    }
    let passes = crate::gui::org_door::passes_of(&inner.text);
    take(gs, &org_id, &inner.from, objects, passes, org_answers::of_note(&inner.text), org_chat::of_note(&inner.text));
    true
}

/// Take a door note the gate let in (engine/org_door.rs `door_item`): judged and merged as any note.
pub(crate) fn take_note(gs: &mut GuiState, org_id: &str, from_hex: &str, objects: Vec<Object>, passes: Vec<crate::gui::org_door::NotePass>, rsvp: Vec<Rsvp>, say: Vec<Line>) {
    take(gs, org_id, from_hex, objects, passes, rsvp, say);
}

/// Judge and take one note's objects (and any parked note it lets in). Its answers (`rsvp`) and
/// chat lines (`say`) are kept once its entries are merged, from a member of my copy or my own key
/// only (`org_answers::take`, `org_chat::take`); a note parked or not taken keeps none (a light
/// item is never set aside).
fn take(gs: &mut GuiState, org_id: &str, from_hex: &str, objects: Vec<Object>, passes: Vec<crate::gui::org_door::NotePass>, rsvp: Vec<Rsvp>, say: Vec<Line>) {
    let me = hex::decode(&gs.profile.profile_public_key).unwrap_or_default();
    let from = hex::decode(from_hex).unwrap_or_default();
    let now = now_ms();
    let mine = gs.chat.orgs_page.objects(org_id).to_vec();
    match mail::judge(org_id, &mine, &objects, &me, &from, now) {
        Take::Merge => {
            let before = org::fold(org_id, &mine, now).ok();
            let was_known = !mine.is_empty();
            let added = gs.chat.orgs_page.add(org_id, objects);
            crate::engine::org_door::take_passes(gs, org_id, from_hex, &passes);
            if !rsvp.is_empty() {
                let st = org::fold(org_id, gs.chat.orgs_page.objects(org_id), now).ok();
                gs.chat.orgs_page.answers_edit(org_id, |book| org_answers::take(book, st.as_ref(), &me, &from, &rsvp) > 0);
            }
            if !say.is_empty() {
                // The page's fold, made again only when the log moved (a line changes none).
                let new = gs.chat.orgs_page.take_lines(org_id, &me, &from, &say);
                crate::engine::org_chat::heard_lines(gs, org_id, from_hex, &new);
            }
            if added == 0 {
                return;
            }
            let after = org::fold(org_id, gs.chat.orgs_page.objects(org_id), now).ok();
            if let (Some(b), Some(a)) = (before.as_ref(), after.as_ref()) {
                forward_joins(gs, org_id, b, a, &me);
                crate::engine::org_door::after_change(gs, org_id, b, a);
                crate::engine::org_chat::heard_news(gs, org_id, b, a);
            }
            if !was_known {
                if let Ok(st) = org::fold_invitation(org_id, gs.chat.orgs_page.objects(org_id), now) {
                    gs.chat.orgs_page.note_invitation(org_id, &st, &me, now);
                }
            }
            // Notes waiting for the log that proves their sender: judged again now.
            let parked: Vec<(String, String, Vec<Object>)> = {
                let p = &mut gs.chat.orgs_page.mail.parked;
                let (these, rest): (Vec<_>, Vec<_>) = std::mem::take(p).into_iter().partition(|(o, _, _)| o == org_id);
                *p = rest;
                these
            };
            for (o, f, objs) in parked {
                take(gs, &o, &f, objs, Vec::new(), Vec::new(), Vec::new());
            }
        }
        Take::Park => {
            let p = &mut gs.chat.orgs_page.mail.parked;
            if p.len() >= mail::PARKED_MAX {
                p.remove(0);
            }
            p.push((org_id.to_string(), from_hex.to_string(), objects));
        }
        Take::Drop(why) => log::info!("[orgs] an organisation note was not taken ({why})"),
    }
}

/// The inviter's part: each member who joined through my invitation in this merge gets the whole
/// log as ONE stream item (BUG-510), streamed by the device that signed the invitation, or by
/// another of mine only when that one has signed nothing for a day (X3, BUG-504: every device of
/// the inviter streamed each join against one key's door budget); every device forwards the
/// acceptance to every other member.
fn forward_joins(gs: &mut GuiState, org_id: &str, before: &org::OrgState, after: &org::OrgState, me: &[u8]) {
    let joined = mail::joined_by_my_invitation(before, after, me);
    if joined.is_empty() {
        return;
    }
    let now = now_ms();
    let mut items = Vec::new();
    for (key, accept_id) in joined {
        let invite = after.log.iter().find(|l| l.entry_id == accept_id).and_then(|l| match &l.act {
            Some(org::Act::Accept { invite }) => Some(invite.clone()),
            _ => None,
        });
        let streams = match (gs.chat.orgs_page.door(), invite) {
            (Some(rec), Some(inv)) => rec.streams_join(org_id, &inv, after, me, now),
            _ => true,
        };
        if streams {
            items.push(mail::join_stream(org_id, &hex::encode(&key), 0));
        }
        for m in after.members.values().filter(|m| m.key != key && m.key.as_slice() != me) {
            items.push(mail::delivery(org_id, &hex::encode(&m.key), std::slice::from_ref(&accept_id)));
        }
    }
    gs.chat.orgs_page.queue(items);
}

#[cfg(test)]
#[path = "org_mail_tests.rs"]
mod tests;
