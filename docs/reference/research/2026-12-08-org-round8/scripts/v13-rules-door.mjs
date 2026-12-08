// v13-rules copy (rules critic, 2026-12-08) of v12-rules-door.mjs: policy v13 = v12own (a switch keeps the removal row beneath it
// with its own org_until; cert_restore brings it back while that is ahead, else deletes the switch; the device then
// reads at once and checks it), plus perRow: D5 'neither renews nor resends under that serial while that row stands'
// (the undecided state ends when no removal row holds the serial).
// v12-rules copy (rules critic, 2026-12-08) of v11-rules-door.mjs. Added: policy v12 = v11 + D5 *Kinds* as v12 writes it
// (a switch over a removal row keeps that row beneath it; cert_restore of that switch turns it back into the removal with
// its tag and the later org_until, then the device checks it as Reconciling says); switch toggles with ids/prev and a
// per-cycle "off" measure (as the delivery critic's v12 model); cfg.pushOut [{id, d}]: from day d the entry is gone
// from every store and from the truth (S3' push-out by its signer).
// v11-rules copy (rules critic, 2026-12-08) of the delivery critic's v10-delivery-door.mjs. Added: tag 'keeperRec' (v11's
// keeping entry to any depth, newest stored first, among HELD entries only), policy v11 (mark on drop, write at the
// next read naming the newest keeping entry not yet named in a dropped-note write), v11_noRot (mark, keeperRec, one
// tag), v10rules (the rules critic's v10 line: write on drop, rotation), v11_mem (v11 with marks and named tags
// kept in memory only: reset on every fresh connection, i.e. an app restart or website reload).
// v10 D4/D5 removal rows across the devices of ONE key (Pia), day by day, with sessions (v9 model, with v10 policies).
// v10 change in the note step: D3 drops ANY note of M processed while M is lost here, including notes M sent before
// the removal that arrive after it (v9 model skipped those, which hid the once-per-tag spend below).
// Delivery critic, 2026-12-08. Implements v9 section 3 D5 as WRITTEN, plus candidate fixes behind flags.
//
// Membership: events {id, d, kind: 'join'|'loss'|'void', voids:[ids], past:[ids]}. An entry is active when held
// and not voided by an active held entry (C4' chains: a void can void a void). M is lost when an active loss is
// held, current when a join is held and no active loss, none when no join is held. A device's `inert` set models a
// device on another version of a page (entries inert there).
// Relay: one row for M's serial {kind, until, tag}; a pass accepted while d <= passUntil and no row.
// Session (one connection): fetch mailbox (notes of events from the last 7 days, D7) -> Reconciling read ->
// catch up (X2: every reachable entry) -> batch (renewal, read first). A persistent connection keeps going on the
// next days: live notes, continuous catch-up, batches when due; a read only at a batch or event (v9) or also daily.
// Policy flags:
//   trigger : 'literal'  = write on storing an entry of kind loss that leaves M lost (D5: "once it stores the entry
//                          by which that key lost membership (removed, ... withdrawn under N5, its joining voided)")
//             'transition' = write whenever storing any entry turns M from not-lost to lost
//   tag     : 'trigger' = the stored loss (D5: "the loss entry's id"); for writes without a stored entry, the newest
//                         active loss.   'keeper' = the newest-stored entry that keeps M lost now (an active loss, or
//                         an active entry that voided what had undone one)
//   daily   : a cert_list read once a day while connected (v9: once per connection and per batch only)
//   catchAll: catch up before ANY deletion or switch restore (v9: only when no held loss matches the tag)
//   twoWay  : the author's offered fix (section 7 choice 2): write a missing row for M lost here while rows < 4096
//             and within 187 days of `lostDay` ('loss' = the day it stored the loss entry; 'last' = last turned lost)
//   observer: author's narrow N1 fix: a device that finds a switch row it knew of gone writes the removal row
//   dropWrite: critic's fix: a device that DROPS a door note from a key lost here (D3) writes the row if none
import { writeFileSync } from 'node:fs';
const P = {
  v9:        { trigger: 'literal',    tag: 'trigger', daily: false },
  v9daily:   { trigger: 'literal',    tag: 'trigger', daily: true },
  A_offered: { trigger: 'literal',    tag: 'trigger', daily: false, twoWay: true, lostDay: 'loss' },
  B_catch:   { trigger: 'transition', tag: 'keeper',  daily: true,  catchAll: true },
  C_drop:    { trigger: 'transition', tag: 'keeper',  daily: true,  dropWrite: true },
  C_once:    { trigger: 'transition', tag: 'keeper',  daily: true,  dropWrite: true, dropOnce: true },
  A_daily:   { trigger: 'literal',    tag: 'trigger', daily: true,  twoWay: true, lostDay: 'loss' },
  v10:       { trigger: 'transition', tag: 'keeper',  daily: true,  dropWrite: true, dropSpendOnRead: true }, // as written: read on drop, once per tag spent by the read
  v12:       { trigger: 'transition', tag: 'keeperRec', daily: true, dropMark: true, cycle: true, stack: true },
  v12own:    { trigger: 'transition', tag: 'keeperRec', daily: true, dropMark: true, cycle: true, stack: true, ownUntil: true },
  v13:       { trigger: 'transition', tag: 'keeperRec', daily: true, dropMark: true, cycle: true, stack: true, ownUntil: true, perRow: true },
  v11:       { trigger: 'transition', tag: 'keeperRec', daily: true, dropMark: true, cycle: true },
  v11_noRot: { trigger: 'transition', tag: 'keeperRec', daily: true, dropMark: true },
  v11_mem:   { trigger: 'transition', tag: 'keeperRec', daily: true, dropMark: true, cycle: true, memOnly: true },
  v10rules:  { trigger: 'transition', tag: 'keeperRec', daily: true, dropWrite: true, dropOnce: true, cycle: true },
  v10fix:    { trigger: 'transition', tag: 'keeper',  daily: true,  dropMark: true },   // mark on drop, write at the next read, once per tag spent only by a write
  C_drop_lit:{ trigger: 'literal',    tag: 'trigger', daily: false, dropWrite: true },
};
export function run(cfg, polName) {
  const pol = P[polName];
  const { events, devices, days = 420, passUntil0 = 180, mSends = () => false, truthView } = cfg;
  const ev = new Map(events.map((e) => [e.id, e]));
  let row = null, passUntil = passUntil0;
  const C = { writes: 0, deletes: 0, wrongDeletes: [], wrongWrites: [], reads: 0, mNotesProcessedByUnaware: 0, mNotesDropped: 0, renewals: [] };
  const pushOut = cfg.pushOut || []; const gone = (id, d) => pushOut.some((p) => p.id === id && d >= p.d);
  const truthHeld = (d) => new Set(events.filter((e) => e.d <= d && !gone(e.id, d)).map((e) => e.id));
  const activeIn = (id, held, inert) => { if (!held.has(id) || inert.has(id)) return false;
    for (const f of held) { const e = ev.get(f); if (e.voids && e.voids.includes(id) && activeIn(f, held, inert)) return false; } return true; };
  const stateOf = (held, inert = new Set()) => { if (![...held].some((id) => ev.get(id).kind === 'join' && activeIn(id, held, inert))) return 'none';
    for (const id of held) if (ev.get(id).kind === 'loss' && activeIn(id, held, inert)) return 'lost'; return 'current'; };
  const truthState = (d) => stateOf(truthHeld(d), truthView ? devices[truthView].inert || new Set() : new Set());
  const D = {};
  for (const [k, spec] of Object.entries(devices)) D[k] = { k, spec, held: new Set(), order: [], inert: spec.inert || new Set(), parked: [],
    lostDay: null, lossStoredDay: null, undecided: false, pending: false, caught: false, knowsSwitch: false, myUntil: passUntil0, seenNotes: new Set() };
  const st = (X) => stateOf(X.held, X.inert);
  let today = 0;
  const keepersRec = (X) => { const depth = new Map();
    for (const id of X.held) if (ev.get(id).kind === 'loss' && activeIn(id, X.held, X.inert)) depth.set(id, 0);
    let grew = true; while (grew) { grew = false; for (const x of X.held) { if (depth.has(x) || !activeIn(x, X.held, X.inert)) continue; const e = ev.get(x); if (!e.voids) continue;
      for (const u of e.voids) { const ue = ev.get(u); if (!X.held.has(u) || !ue.voids) continue; if (ue.voids.some((k) => depth.has(k))) { depth.set(x, 1); grew = true; } } } }
    const ids = [...depth.keys()]; ids.sort((a, b) => X.order.indexOf(b) - X.order.indexOf(a)); return ids; };
  const keeperTag = (X) => { // newest-stored entry keeping M lost
    if (pol.tag === 'keeperRec') return keepersRec(X)[0];
    const keep = [];
    for (const id of X.held) { const e = ev.get(id); if (!activeIn(id, X.held, X.inert)) continue;
      if (e.kind === 'loss') keep.push(id);
      if (e.voids) for (const u of e.voids) { const ue = ev.get(u); if (ue && ue.voids && ue.voids.some((l) => ev.get(l).kind === 'loss' && activeIn(l, X.held, X.inert))) keep.push(id); } }
    keep.sort((a, b) => X.order.indexOf(b) - X.order.indexOf(a)); return keep[0]; };
  const newestActiveLoss = (X) => [...X.order].reverse().find((id) => ev.get(id).kind === 'loss' && activeIn(id, X.held, X.inert));
  const tagFor = (X, trig) => (pol.tag === 'keeper' || pol.tag === 'keeperRec') ? keeperTag(X) : (trig || newestActiveLoss(X));
  const write = (X, why, trig, tg) => { if (row) return; row = { kind: 'removal', until: today + 187, tag: tg || tagFor(X, trig), by: X.k, why };
    C.writes++; if (truthState(today) === 'current') C.wrongWrites.push(`${today}${X.k[0]}:${why}`); };
  const del = (X, why) => { if (truthState(today) === 'lost') C.wrongDeletes.push(`${today}${X.k[0]}:${why}`); row = null; C.deletes++;
    X.undecided = false; if (st(X) === 'current') renew(X, 'after-delete'); };
  const renew = (X, why) => { passUntil = Math.max(passUntil, today + 180); X.myUntil = today + 180; C.renewals.push(`${today}${X.k[0]}`); };
  // Reconciling (one read of cert_list)
  const reconcile = (X, why) => { C.reads++;
    if (pol.dropMark && X.marked) { X.dropped = X.dropped || new Set(); if (row) X.marked = false; else if (st(X) === 'lost') { X.marked = false;
      const tg = pol.cycle ? keepersRec(X).find((k) => !X.dropped.has(k)) : tagFor(X); if (tg && !X.dropped.has(tg)) { X.dropped.add(tg); write(X, 'drop-mark', undefined, tg); } } else X.marked = false; }
    if (row && row.kind === 'switch') X.knowsSwitch = true;
    if (pol.observer && X.knowsSwitch && (!row || row.kind !== 'switch')) { X.knowsSwitch = false; if (!row && st(X) === 'lost') write(X, 'observer'); }
    if (pol.perRow && !(row && row.kind === 'removal')) X.undecided = false; // v13: 'while that row stands'
    if (row && row.kind === 'removal') { const s = st(X);
      if (s === 'current') { const holds = X.held.has(row.tag);
        if ((!holds || pol.catchAll) && !X.caught) { X.undecided = true; X.pending = true; }
        else if (holds) del(X, why); else X.undecided = true; // unable: leave, no renew
      } else X.undecided = false; }
    if (pol.twoWay && !row && st(X) === 'lost') { const base = pol.lostDay === 'loss' ? X.lossStoredDay : X.lostDay; if (today - base <= 187) write(X, 'twoWay'); } };
  const storeOne = (X, id) => { const e = ev.get(id); if (X.held.has(id)) return true; if (gone(id, today)) return false; // pushed out of every store: no one can send it
    if ((e.past || []).some((p) => !X.held.has(p))) { if (!X.parked.includes(id)) X.parked.push(id); return false; }
    const before = st(X); X.held.add(id); X.order.push(id); const after = st(X);
    if (e.kind === 'loss' && after === 'lost') X.lossStoredDay = today;
    if (after === 'lost' && before !== 'lost') X.lostDay = today;
    const fire = pol.trigger === 'literal' ? (e.kind === 'loss' && after === 'lost') : (before !== 'lost' && after === 'lost');
    if (fire) { C.reads++; if (!row) write(X, 'on-store', id); else if (row.kind === 'switch') X.knowsSwitch = true; }
    if (before === 'lost' && after === 'current') reconcile(X, 'undo-event'); // D4: "the row is deleted as Reconciling says"
    X.parked = X.parked.filter((p) => !X.held.has(p)); for (const p of [...X.parked]) storeOne(X, p);
    return true; };
  const mailbox = (X, d) => { for (const e of events) if (e.d <= d && d - e.d <= 7 && (!X.spec.mailboxGets || X.spec.mailboxGets(e, d))) storeOne(X, e.id);
    processNotes(X, d); };
  const catchUp = (X, d, stopAfter) => { const list = (X.spec.catchOrder ? X.spec.catchOrder.map((id) => ev.get(id)) : events).filter((e) => e.d <= d && X.spec.gets(e, d));
    for (const e of list) { storeOne(X, e.id); if (stopAfter && e.id === stopAfter) return false; }
    X.caught = true; if (X.pending) { X.pending = false; reconcile(X, 'after-catch-up'); } return true; };
  const batch = (X) => { if (st(X) !== 'current') return; const due = X.myUntil - today < 90;
    if (!due) return; reconcile(X, 'before-batch'); if (st(X) === 'current' && !row && !X.undecided) renew(X, 'due'); };
  // M's notes: one a day on days mSends(d), accepted into the mailbox while the door is open; kept 7 days.
  const notes = [];
  const processNotes = (X, d) => { for (const n of notes) if (!X.seenNotes.has(n) && d - n <= 7 && n <= d) { X.seenNotes.add(n);
      const s = st(X), removedAtSend = truthState(n) === 'lost';
      if (s === 'current') { if (removedAtSend) C.mNotesProcessedByUnaware++; continue; }
      if (s !== 'lost') continue;
      if (removedAtSend) C.mNotesDropped++;
      dropStep(X); } };
  const dropStep = (X) => { const tg = tagFor(X); X.dropped = X.dropped || new Set();
    if (pol.dropMark) { X.marked = true; return; }
    if (pol.dropSpendOnRead) { if (X.dropped.has(tg)) return; X.dropped.add(tg); C.reads++; if (!row) write(X, 'drop'); return; }
    if (pol.dropWrite && pol.cycle) { if (row) return; const t2 = keepersRec(X).find((k) => !X.dropped.has(k)); if (t2) { X.dropped.add(t2); write(X, 'drop', undefined, t2); } return; }
    if (pol.dropWrite && !row && (!pol.dropOnce || !X.dropped.has(tg))) { X.dropped.add(tg); write(X, 'drop'); } };
  const actions = cfg.actions || [];
  const doActions = (X, d) => { for (const a of actions) if (a.d <= d && a.by === X.k && !a.done) {
      if (a.prev && !actions.find((b) => b.id === a.prev && b.done)) continue;
      if (a.act === 'off') { if (row && row.kind === 'removal') row = { kind: 'switch', until: d + 187, under: pol.stack ? { ...row } : null }; else if (row) row.until = d + 187; else row = { kind: 'switch', until: d + 187 };
        X.knowsSwitch = true; a.done = true; a.doneDay = d; }
      else if (a.act === 'on') { if (!actions.some((b) => b.act === 'off' && b.done && b.doneDay <= d && (!a.prev || b.id === a.prev))) continue; if (pol.catchAll && !X.caught) continue;
        if (row && row.kind === 'switch') row = (pol.stack && row.under && (!pol.ownUntil || row.under.until >= d)) ? { ...row.under, until: pol.ownUntil ? row.under.until : Math.max(row.under.until, row.until) } : null;
        a.done = true; a.doneDay = d; X.knowsSwitch = false;
        if (st(X) === 'lost') write(X, 'after-restore'); else if (pol.stack && row && row.kind === 'removal') reconcile(X, 'after-restore'); } } };
  const wrong = { open: [], shut: [] };
  for (let d = 1; d <= days; d++) { today = d;
    if (row && d > row.until) row = null;
    for (const p of pushOut) if (p.d === d) for (const X of Object.values(D)) { X.held.delete(p.id); X.order = X.order.filter((o) => o !== p.id); }
    for (const X of Object.values(D)) { const S = X.spec.session(d); if (!S) { X.caught = false; X.connected = false; continue; }
      const fresh = S.start === d || !X.connected; X.connected = true;
      if (fresh) { X.caught = false; if (pol.memOnly) { X.dropped = new Set(); X.marked = false; } mailbox(X, d); reconcile(X, 'connect');
        if (S.dark === 'afterReconcile') { doActions(X, d); X.connected = false; continue; }
        const done = catchUp(X, d, S.stopAfter); if (!done) { X.connected = false; continue; }
        doActions(X, d); batch(X);
      } else { mailbox(X, d); catchUp(X, d); if (pol.daily) reconcile(X, 'daily'); doActions(X, d); batch(X); }
      if (S.end === d) X.connected = false; }
    const open = d <= passUntil && !row; const t = truthState(d);
    let off = false; for (const a of actions) if (a.act === 'off' && a.done && a.doneDay <= d) { const on = actions.find((b) => b.act === 'on' && b.done && b.prev === a.id) || (!a.id && actions.find((b) => b.act === 'on' && b.done && !b.prev)); if (!on || on.doneDay > d) off = true; }
    if (mSends(d) && open) notes.push(d);
    if ((t === 'lost' || off) && open) wrong.open.push(d); else if (t === 'current' && !off && row) wrong.shut.push(d);
  }
  const span = (a) => a.length ? `${a.length} d (${a[0]}..${a[a.length - 1]})` : 'none';
  return { open: span(wrong.open), shut: span(wrong.shut), writes: C.writes, deletes: C.deletes, wrongDeletes: C.wrongDeletes.join(' ') || '-',
    wrongWrites: C.wrongWrites.length, reads: C.reads, unawareProcessed: C.mNotesProcessedByUnaware, dropped: C.mNotesDropped };
}
// ---- schedules
export const daily = (a, b) => (d) => (d >= a && d <= b ? { start: d, end: d } : null);          // reconnects every day
export const held = (a, b) => (d) => (d >= a && d <= b ? { start: a, end: b } : null);           // one connection a..b
export const once = (x, extra = {}) => (d) => (d === x ? { start: x, end: x, ...extra } : null);
export const any = (...fs) => (d) => { for (const f of fs) { const r = f(d); if (r) return r; } return null; };
export const all = () => true;
