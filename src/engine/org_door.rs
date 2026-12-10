//! The organisation door, rung 0 (2026-12-09; docs/reference/research/2026-12-08-org-round8/design.md,
//! section 3): the desktop's half that talks to the relay. The rules are src/gui/org_door.rs; the
//! relay's half is src/relay/handlers/door.rs; the delivery it rides on is src/engine/org_mail.rs.
//!
//! - [`door_item`]: THE arrival rule for door mail (D3), first in every reader of `dm_new` and fetch
//!   items (engine/mailbox.rs, engine/bg_connections.rs). An item the relay marked `"door":"org"`
//!   never reaches chat: it is opened, and only an organisation note that passes the gate goes on to
//!   the organisation layer; anything else is dropped (downloaded, never shown).
//! - [`tick`] (every frame, from the delivery pump): once per connection after the mailbox is read,
//!   and at least daily while connected, `cert_list` asks for this key's own rows; a key that turned
//!   lost or a new member asks again (`DoorLive::ask`). Every batch of mints, renewals, resends,
//!   removal rows and deletions follows a read ([`on_rows`]), so nothing is decided from a kept copy.
//! - [`passes_for`] (the pump, per delivery): mints the passes owed to that delivery's recipient,
//!   from the relay's day (every `dm_batch` states it), and adds those a newcomer asked me to forward.
//! - [`door_of`]: the `org_pass` (the recipient's pass for me), `carries_pass` and the self-copy's
//!   `door` on each `dm_put`.

use serde_json::Value;

use humanity_protocol::org::{self, OrgState};
use humanity_protocol::pq_crypto::{build_org_pass, ORG_PASS_ALL};

use crate::gui::org_door::{self as door, Gate, NotePass, Row};
use crate::gui::org_mail::{self as mail, OutItem};
use crate::gui::GuiState;

/// The longest a connection goes without reading its rows (D5: at least once a day).
const READ_EVERY: std::time::Duration = std::time::Duration::from_secs(24 * 60 * 60);

/// The door allowance the reserve counts against until the relay has stated its own (`door_day_mib`
/// beside `today` in every `dm_batch`, BUG-499): the relay's default.
const DAY_BUDGET: u64 = 256 * 1024 * 1024;

fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

fn send(gs: &GuiState, frame: Value) {
    if let Some(c) = gs.ws_client.as_ref().filter(|c| c.is_connected()) {
        c.send(&frame.to_string());
    }
}

/// Every organisation this device holds, folded.
fn folded(gs: &GuiState) -> Vec<(String, OrgState)> {
    let now = now_ms();
    gs.orgs_page.org_ids().into_iter().filter_map(|id| org::fold(&id, gs.orgs_page.objects(&id), now).ok().map(|st| (id, st))).collect()
}

/// The entry ids, in the order this device stored them, of each organisation where a removal row
/// may be written at this read (a key waiting for its row, or a dropped note's mark): the newest
/// keeping entry is named by that order (D5). Others are not hashed.
fn stored_order(gs: &GuiState) -> std::collections::BTreeMap<String, Vec<String>> {
    let Some(rec) = gs.orgs_page.door() else { return Default::default() };
    let wanted: std::collections::BTreeSet<&str> = rec.lost.iter().map(|(o, _)| o.as_str()).chain(rec.marks.values().filter(|m| m.pending).map(|m| m.org.as_str())).collect();
    wanted.into_iter().map(|o| (o.to_string(), gs.orgs_page.objects(o).iter().filter_map(|x| x.object_id().ok().map(|h| h.to_hex())).collect())).collect()
}

/// The relay's day and its own daily door allowance, from a `dm_batch` page (engine/mailbox.rs,
/// engine/bg_connections.rs).
pub(crate) fn note_today(gs: &mut GuiState, frame: &Value) {
    if let Some(t) = frame.get("today").and_then(Value::as_i64).filter(|t| *t > 0) {
        gs.orgs_page.door_live.today = Some(t);
    }
    if let Some(mib) = frame.get("door_day_mib").and_then(Value::as_u64).filter(|m| *m > 0) {
        gs.orgs_page.door_live.budget = Some(mib * 1024 * 1024);
    }
}

/// Ask for this key's own rows now.
pub(crate) fn ask(gs: &mut GuiState, now: std::time::Instant) {
    send(gs, serde_json::json!({ "type": "cert_list" }));
    gs.orgs_page.door_live.asked_at = Some(now);
    gs.orgs_page.door_live.ask = false;
}

/// Every frame, from the delivery pump: read the rows once per connection (after the mailbox), at
/// least daily, and whenever something asked for a read; queue the passes owed.
pub(crate) fn tick(gs: &mut GuiState, now: std::time::Instant) {
    if !gs.ws_client.as_ref().is_some_and(|c| c.is_connected()) {
        gs.orgs_page.door_live.asked_at = None; // a new connection reads again
        return;
    }
    for (org, who, off) in std::mem::take(&mut gs.orgs_page.door_todo) {
        set_switch(gs, &org, &who, off);
    }
    if !crate::engine::dm::mailbox_read(gs) || gs.orgs_page.org_ids().is_empty() {
        return;
    }
    if gs.orgs_page.door_live.read_due(now, READ_EVERY) {
        ask(gs, now);
    }
}

/// `cert_rows`: the relay's answer to `cert_list`. Reconcile (gui/org_door.rs `reconcile`), then act:
/// withdraw and restore rows, mint and renew passes, send again the ones not yet used.
pub(crate) fn on_rows(gs: &mut GuiState, frame: &Value) {
    let Some(today) = frame.get("today").and_then(Value::as_i64) else { return };
    gs.orgs_page.door_live.today = Some(today);
    let (Some(seed), me) = (gs.private_key_bytes.clone(), gs.profile_public_key.clone()) else { return };
    if !crate::engine::org_mail::ensure(gs) {
        return;
    }
    let rows: Vec<Row> = frame.get("rows").and_then(Value::as_array).into_iter().flatten().filter_map(Row::from_json).collect();
    let live = &mut gs.orgs_page.door_live;
    live.removal_rows = rows.iter().filter(|r| r.kind == "removal").map(|r| r.serial.clone()).collect();
    live.full = rows.len() >= door::ROWS_MAX && rows.iter().all(|r| r.kind == "switch");
    let orgs = folded(gs);
    let stored = stored_order(gs);
    let Some(plan) = gs.orgs_page.door_edit(|rec| door::reconcile(rec, &seed, &me, &orgs, &stored, &rows, today)) else { return };
    for (serial, kind, tag) in &plan.revoke {
        let mut f = serde_json::json!({ "type": "cert_revoke", "serial": serial, "org": kind });
        if let Some(t) = tag {
            f["tag"] = t.clone().into();
        }
        send(gs, f);
    }
    for (serial, kind) in &plan.restore {
        send(gs, serde_json::json!({ "type": "cert_restore", "serial": serial, "org": kind }));
    }
    gs.orgs_page.door_live.blocked = plan.blocked.clone();
    gs.orgs_page.door_edit(|rec| {
        for (org, who, days) in &plan.mint {
            rec.owe(org, who, *days);
        }
    });
    // Passes sent again as they are (D4, *Resend until used*).
    let mut items = Vec::new();
    for (org, who) in &plan.resend {
        let pass = gs.orgs_page.door_edit(|rec| {
            let g = rec.given.get_mut(&(org.clone(), who.clone()))?;
            g.sent_day = today;
            Some(g.pass.clone())
        });
        if let Some(Some(pass)) = pass {
            items.push(route(gs, &orgs, org, who, NotePass { from: None, to: None, pass }, today));
        }
    }
    gs.orgs_page.queue(items);
    queue_owed(gs, &orgs, today);
}

/// Where a pass of mine for `who` goes: straight to them when I hold their pass (or they hold an
/// invitation of mine: the invitation travels that way), else through a forwarder (D4: the
/// inviter first, any member whose pass I hold) with `to` naming them.
fn route(gs: &GuiState, orgs: &[(String, OrgState)], org: &str, who: &str, mut p: NotePass, today: i64) -> OutItem {
    let direct = OutItem { org: org.to_string(), to: who.to_string(), ids: Vec::new(), passes: vec![p.clone()] };
    let (Some(rec), Some((_, st))) = (gs.orgs_page.door(), orgs.iter().find(|(o, _)| o == org)) else { return direct };
    let me = hex::decode(&gs.profile_public_key).unwrap_or_default();
    if rec.held_for(org, who, today).is_some() || !door::is_member(st, &me) {
        return direct;
    }
    match door::forwarder(rec, org, st, &me, today).filter(|f| f != who) {
        Some(f) => {
            p.to = Some(who.to_string());
            OutItem { org: org.to_string(), to: f, ids: Vec::new(), passes: vec![p] }
        }
        None => direct,
    }
}

/// Queue a delivery for every pass owed that no waiting delivery to its recipient will carry.
fn queue_owed(gs: &mut GuiState, orgs: &[(String, OrgState)], today: i64) {
    let owed: Vec<(String, String)> = gs.orgs_page.door().map(|r| r.owed.keys().cloned().collect()).unwrap_or_default();
    let mut items = Vec::new();
    for (org, who) in owed {
        let waiting = (0..gs.orgs_page.outbox_len()).filter_map(|i| gs.orgs_page.outbox_item(i)).any(|i| i.org == org && i.to == who);
        if waiting {
            continue;
        }
        let me = hex::decode(&gs.profile_public_key).unwrap_or_default();
        let holds = gs.orgs_page.door().is_some_and(|r| r.held_for(&org, &who, today).is_some());
        let st = orgs.iter().find(|(o, _)| o == &org).map(|(_, s)| s);
        if holds || st.is_none_or(|s| !door::is_member(s, &me)) {
            items.push(OutItem { org, to: who, ..OutItem::default() });
            continue;
        }
        // Through a forwarder: the pass is minted now, so the forwarder's note carries it.
        if let Some(p) = mint(gs, &org, &who, today) {
            items.push(route(gs, orgs, &org, &who, NotePass { from: None, to: None, pass: p }, today));
        }
    }
    gs.orgs_page.queue(items);
}

/// Mint the pass owed to `who` for `org` (removing the owing) from the relay's `today`. None when
/// nothing is owed, it cannot be minted here (no seed, no server address), or a row stands under its
/// serial (D4: never under a serial holding a row this device has not deleted).
fn mint(gs: &mut GuiState, org: &str, who: &str, today: i64) -> Option<String> {
    let days = *gs.orgs_page.door()?.owed.get(&(org.to_string(), who.to_string()))?;
    let seed = gs.private_key_bytes.clone()?;
    let me = gs.profile_public_key.clone();
    let aud = crate::engine::dm::pass_audience(gs)?;
    let serial = door::serial(&seed, org, who);
    if gs.orgs_page.door_live.blocked.contains(&serial) || gs.orgs_page.door().is_some_and(|r| r.is_off(org, who)) {
        gs.orgs_page.door_edit(|r| r.owed.remove(&(org.to_string(), who.to_string())));
        return None;
    }
    let until = today + days;
    let pass = build_org_pass(&seed, &aud, &me, who, &serial, until, today).ok()?;
    gs.orgs_page.door_edit(|r| {
        r.owed.remove(&(org.to_string(), who.to_string()));
        r.given.insert((org.to_string(), who.to_string()), door::Given { serial, until, pass: pass.clone(), sent_day: today, used: false });
    });
    Some(pass)
}

/// The passes one delivery carries as it goes out: those it was queued with, the pass owed to its
/// recipient (minted now), and those a newcomer asked me to forward to them.
pub(crate) fn passes_for(gs: &mut GuiState, item: &OutItem) -> Vec<NotePass> {
    let mut out = item.passes.clone();
    if item.to == gs.profile_public_key {
        return out;
    }
    if let Some(today) = gs.orgs_page.door_live.today {
        if let Some(p) = mint(gs, &item.org, &item.to, today) {
            out.push(NotePass { from: None, to: None, pass: p });
        }
    }
    if let Some(Some(fw)) = gs.orgs_page.door_edit(|r| r.forward.remove(&(item.org.clone(), item.to.clone()))) {
        out.extend(fw);
    }
    out
}

/// The door fields of one `dm_put` of a delivery: the recipient's pass for me (when I hold a good
/// one), whether the note carries passes, and `"door":"org"` on a self-copy.
pub(crate) fn door_of(gs: &GuiState, item: &OutItem, put: &mut Value, carries: bool) {
    if item.to == gs.profile_public_key {
        put["door"] = "org".into();
        return;
    }
    let today = gs.orgs_page.door_live.today;
    let held = today.and_then(|t| gs.orgs_page.door()?.held_for(&item.org, &item.to, t).map(|h| h.pass.clone()));
    if let Some(p) = held {
        put["org_pass"] = p.into();
        if carries {
            put["carries_pass"] = true.into();
        }
    }
}

/// Whether a delivery waits for the reserve (D4, *A reserve*): with under 64 MiB of the day's door
/// budget left, only this person's own changes (and their passes) go; histories and answers wait.
pub(crate) fn waits_for_reserve(gs: &GuiState, item: &OutItem) -> bool {
    let Some(today) = gs.orgs_page.door_live.today else { return false };
    // The allowance is the relay's own when it stated one (`in_reserve` reads it), else the default.
    if !gs.orgs_page.door_live.in_reserve(today, DAY_BUDGET) {
        return false;
    }
    if gs.orgs_page.door_live.budget_out == Some(today) {
        return true;
    }
    let me = hex::decode(&gs.profile_public_key).unwrap_or_default();
    !gs.orgs_page.pick(&item.org, &item.ids).iter().all(|o| o.author_public_key == me)
}

/// Count a door put's bytes against today's budget.
pub(crate) fn spent(gs: &mut GuiState, put: &Value) {
    if put.get("org_pass").is_some() {
        if let Some(t) = gs.orgs_page.door_live.today {
            gs.orgs_page.door_live.spend(t, put.to_string().len() as u64);
        }
    }
}

/// The relay refused a door note for the day's budget: none go until its next day.
pub(crate) fn budget_out(gs: &mut GuiState) {
    gs.orgs_page.door_live.budget_out = gs.orgs_page.door_live.today;
}

/// The relay refused a door note as reach. A pass of theirs I held that ran out by the relay's day
/// (its last day today or before) is forgotten, and true is returned: the note goes again the
/// ordinary way. A pass still within its day that was refused was WITHDRAWN (they switched me off,
/// or count me as removed): it is kept, false is returned, and the note does not go round by the
/// ordinary way (BUG-492). False too when I held none (an ordinary refusal).
pub(crate) fn forget_ran_out(gs: &mut GuiState, item: &OutItem) -> bool {
    let today = gs.orgs_page.door_live.today.unwrap_or(0);
    let key = (item.org.clone(), item.to.clone());
    let ran_out = gs.orgs_page.door().and_then(|r| r.held.get(&key)).is_some_and(|h| h.until <= today);
    if ran_out {
        gs.orgs_page.door_edit(|r| r.held.remove(&key));
    }
    ran_out
}

/// The passes a taken note carried (engine/org_mail.rs `take`, after the judge let it in), from
/// `from` in organisation `org`: mine are checked and kept; ones for another member are forwarded
/// when both are current members here (D4, the forwarder); a newcomer's pass for me makes me answer
/// with mine (D4, *Members answer directly*).
pub(crate) fn take_passes(gs: &mut GuiState, org: &str, from: &str, passes: &[NotePass]) {
    if passes.is_empty() {
        return;
    }
    let Some(today) = gs.orgs_page.door_live.today else { return };
    let me = gs.profile_public_key.clone();
    let st = org::fold(org, gs.orgs_page.objects(org), now_ms()).ok();
    let member = |k: &str| st.as_ref().is_some_and(|s| hex::decode(k).is_ok_and(|b| door::is_member(s, &b)));
    for p in passes {
        let issuer = p.from.clone().unwrap_or_else(|| from.to_string());
        let grantee = p.to.clone().unwrap_or_else(|| me.clone());
        if grantee == me {
            let kept = gs.orgs_page.door_edit(|r| r.keep_held(org, &issuer, &me, &p.pass, today)).unwrap_or(false);
            let answer = kept && member(&issuer) && gs.orgs_page.door().is_some_and(|r| !r.given.contains_key(&(org.to_string(), issuer.clone())));
            if answer {
                gs.orgs_page.door_edit(|r| r.owe(org, &issuer, humanity_protocol::pq_crypto::ORG_PASS_DAYS));
                gs.orgs_page.door_live.ask = true;
            }
        } else if member(&grantee) && member(&issuer) && issuer != me {
            // I am the forwarder: it goes in that member's next note (`passes_for`).
            let fw = NotePass { from: Some(issuer.clone()), to: None, pass: p.pass.clone() };
            gs.orgs_page.door_edit(|r| r.forward.entry((org.to_string(), grantee.clone())).or_default().push(fw));
            gs.orgs_page.queue(vec![OutItem { org: org.to_string(), to: grantee, ..OutItem::default() }]);
        }
    }
}

/// After a merge or my own signing changed organisation `org` from `before` to `after`: each key
/// that turned lost waits for its removal row, and new members get my pass; both after a read of
/// my rows (D4, D5).
pub(crate) fn after_change(gs: &mut GuiState, org: &str, before: &OrgState, after: &OrgState) {
    let me = hex::decode(&gs.profile_public_key).unwrap_or_default();
    let lost = door::turned_lost(before, after, &me);
    let new_member = after.members.keys().any(|d| !before.members.contains_key(d));
    if lost.is_empty() && !new_member {
        return;
    }
    gs.orgs_page.door_edit(|r| {
        for k in &lost {
            r.lost.insert((org.to_string(), hex::encode(k)));
        }
    });
    gs.orgs_page.door_live.ask = true;
}

/// The arrival rule for door mail (D3): true for every item the relay marked `"door":"org"` (taken
/// or dropped, never shown as a message); false for anything else, which goes on as before.
pub(crate) fn door_item(gs: &mut GuiState, item: &Value) -> bool {
    if item.get("door").and_then(Value::as_str) != Some("org") {
        return false;
    }
    let raw = item.get("content").and_then(Value::as_str).unwrap_or("");
    let Ok(inner) = crate::engine::dm::open_verify_dm(raw, gs) else { return true };
    let me = gs.profile_public_key.clone();
    if inner.to != me || !mail::is_note(&inner.text) {
        log::info!("[orgs] door mail that is not an organisation note for me; dropped, never shown");
        return true;
    }
    let Some((org_id, objects)) = mail::parse_note(&inner.text) else { return true };
    let Some(seed) = gs.private_key_bytes.clone() else { return true };
    if !crate::engine::org_mail::ensure(gs) {
        return true;
    }
    let pass = item.get("pass").and_then(Value::as_str);
    // My copy as a member sees it; where I am no member (yet), as the invitee sees the invitation
    // (a member's fold holds the invitation's own entries, whose `prev` it lacks).
    let me_b = hex::decode(&me).unwrap_or_default();
    let st = org::fold(&org_id, gs.orgs_page.objects(&org_id), now_ms()).ok().filter(|s| door::is_member(s, &me_b)).or_else(|| org::fold_invitation(&org_id, gs.orgs_page.objects(&org_id), now_ms()).ok());
    let verdict = match gs.orgs_page.door() {
        Some(rec) => door::gate(rec, &seed, &me, &org_id, st.as_ref(), &inner.from, pass, now_ms()),
        None => Gate::Drop("no_store"),
    };
    match verdict {
        Gate::Take => {
            if let (Some(p), Some(u)) = (pass, item.get("until").and_then(Value::as_i64)) {
                gs.orgs_page.door_edit(|r| r.used(&org_id, &inner.from, p, u));
            }
            let passes = door::passes_of(&inner.text);
            crate::engine::org_mail::take_note(gs, &org_id, &inner.from, objects, passes);
        }
        Gate::DropAndMark => {
            let serial = pass.unwrap_or_default().to_string();
            let from = inner.from.clone();
            gs.orgs_page.door_edit(|r| {
                let m = r.marks.entry(serial).or_insert_with(|| door::Mark { org: org_id.clone(), who: from, ..Default::default() });
                m.pending = true;
            });
            log::info!("[orgs] a door note from someone no longer a member here; dropped, its pass marked");
        }
        Gate::Drop(why) => log::info!("[orgs] a door note was dropped ({why})"),
    }
    true
}

/// `cert_restored`: a row of mine was deleted, or a switch turned back into the removal row beneath
/// it; either way the rows are read again at once (D5, *Kinds*).
pub(crate) fn on_restored(gs: &mut GuiState, _frame: &Value) {
    gs.orgs_page.door_live.ask = true;
}

/// `cert_refused` (`full`): every one of this key's 4,096 rows is a switch, so a new one has no
/// place; the page says so and passes stop being renewed.
pub(crate) fn on_refused(gs: &mut GuiState, frame: &Value) {
    if frame.get("reason").and_then(Value::as_str) == Some("full") {
        gs.orgs_page.door_live.full = true;
    }
}

/// Turn the door off (`off`) or on for `who` (a member's key hex, or "all" for the whole
/// organisation: one row of its own, D5 *Kinds*, so turning it back on leaves each member's own
/// switch as it was, BUG-497). The record changes at once, so their notes are dropped from now;
/// the relay is told now when connected, and at the next read otherwise.
pub(crate) fn set_switch(gs: &mut GuiState, org: &str, who: &str, off: bool) {
    let Some(seed) = gs.private_key_bytes.clone() else { return };
    let st = org::fold(org, gs.orgs_page.objects(org), now_ms()).ok();
    let Some(frame) = gs.orgs_page.door_edit(|r| r.set_switch(org, who, off)) else { return };
    {
        let (k, revoke) = frame;
        // A key lost here keeps a removal row once its switch is back on: the relay brings back the
        // one beneath, and where none comes back the next read writes one (D5, *Kinds*).
        let lost = k != ORG_PASS_ALL && st.as_ref().is_some_and(|s| hex::decode(&k).is_ok_and(|b| door::is_lost(s, &b)));
        if !revoke && lost {
            gs.orgs_page.door_edit(|r| r.lost.insert((org.to_string(), k.clone())));
        }
        let serial = door::serial(&seed, org, &k);
        let frame = if revoke {
            serde_json::json!({ "type": "cert_revoke", "serial": serial, "org": "switch" })
        } else {
            serde_json::json!({ "type": "cert_restore", "serial": serial, "org": "switch" })
        };
        send(gs, frame);
    }
    gs.orgs_page.flush_store(); // the person's own act is written at once
    gs.orgs_page.door_live.ask = true;
}

