// v10-rules copy of the delivery critic's v9-delivery-door.mjs (rules critic, 2026-12-08), with three added
// policies for v10's dropped-note write: C_once_all ("at most once for each tag" counting the device's transition
// write too), C_once_void (the tag prefers an entry that voided an undo over the loss it keeps), C_once_cycle (a
// dropped-note write uses the newest keeping entry this device has not yet written on a drop). Original header:
// v9 D4/D5 removal rows across the devices of ONE key (Pia), day by day, with sessions.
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
  C_once_all:{ trigger: 'transition', tag: 'keeper',  daily: true,  dropWrite: true, dropOnce: true, onceAll: true },
  C_once_void:{ trigger: 'transition', tag: 'keeperVoid', daily: true, dropWrite: true, dropOnce: true },
  C_fix:     { trigger: 'transition', tag: 'keeperDeep', daily: true, dropWrite: true, dropOnce: true, cycle: true },
  C_fix_nocycle:{ trigger: 'transition', tag: 'keeperDeep', daily: true, dropWrite: true, dropOnce: true },
  C_rec_cycle:{ trigger: 'transition', tag: 'keeperRec', daily: true, dropWrite: true, dropOnce: true, cycle: true },
  C_once_cycle:{ trigger: 'transition', tag: 'keeper', daily: true, dropWrite: true, dropOnce: true, cycle: true },
  A_daily:   { trigger: 'literal',    tag: 'trigger', daily: true,  twoWay: true, lostDay: 'loss' },
  C_drop_lit:{ trigger: 'literal',    tag: 'trigger', daily: false, dropWrite: true },
};
export function run(cfg, polName) {
  const pol = P[polName];
  const { events, devices, days = 420, passUntil0 = 180, mSends = () => false, truthView } = cfg;
  const ev = new Map(events.map((e) => [e.id, e]));
  let row = null, passUntil = passUntil0;
  const C = { writes: 0, deletes: 0, wrongDeletes: [], wrongWrites: [], reads: 0, mNotesProcessedByUnaware: 0, mNotesDropped: 0, renewals: [] };
  const truthHeld = (d) => new Set(events.filter((e) => e.d <= d).map((e) => e.id));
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
  const keepersRec = (X) => { // recursive: active losses, then active entries voiding an entry whose voiding undid a keeper (any depth)
    const depth = new Map(); for (const id of X.held) if (ev.get(id).kind === 'loss' && activeIn(id, X.held, X.inert)) depth.set(id, 0);
    let grew = true; while (grew) { grew = false; for (const x of X.held) { if (depth.has(x) || !activeIn(x, X.held, X.inert)) continue; const e = ev.get(x); if (!e.voids) continue;
      for (const u of e.voids) { const ue = ev.get(u); if (!X.held.has(u) || !ue.voids) continue; for (const k of ue.voids) if (depth.has(k)) { depth.set(x, Math.max(depth.get(x) || 0, depth.get(k) + 2)); grew = true; } } } }
    const ids = [...depth.keys()]; ids.sort((a, b) => X.order.indexOf(b) - X.order.indexOf(a)); if (pol.tag === 'keeperDeep') ids.sort((a, b) => depth.get(b) - depth.get(a)); return ids; };
  const keepers = (X) => { if (pol.tag === 'keeperDeep' || pol.tag === 'keeperRec') return keepersRec(X); const keep = []; const voidK = new Set();
    for (const id of X.held) { const e = ev.get(id); if (!activeIn(id, X.held, X.inert)) continue;
      if (e.kind === 'loss') keep.push(id);
      if (e.voids) for (const u of e.voids) { const ue = ev.get(u); if (ue && ue.voids && ue.voids.some((l) => ev.get(l).kind === 'loss' && activeIn(l, X.held, X.inert))) { keep.push(id); voidK.add(id); } } }
    keep.sort((a, b) => X.order.indexOf(b) - X.order.indexOf(a)); if (pol.tag === 'keeperVoid') keep.sort((a, b) => (voidK.has(b) ? 1 : 0) - (voidK.has(a) ? 1 : 0)); return [...new Set(keep)]; };
  const keeperTag = (X) => { // newest-stored entry keeping M lost
    if (pol.tag === 'keeperVoid' || pol.tag === 'keeperDeep' || pol.tag === 'keeperRec') return keepers(X)[0];
    const keep = [];
    for (const id of X.held) { const e = ev.get(id); if (!activeIn(id, X.held, X.inert)) continue;
      if (e.kind === 'loss') keep.push(id);
      if (e.voids) for (const u of e.voids) { const ue = ev.get(u); if (ue && ue.voids && ue.voids.some((l) => ev.get(l).kind === 'loss' && activeIn(l, X.held, X.inert))) keep.push(id); } }
    keep.sort((a, b) => X.order.indexOf(b) - X.order.indexOf(a)); return keep[0]; };
  const newestActiveLoss = (X) => [...X.order].reverse().find((id) => ev.get(id).kind === 'loss' && activeIn(id, X.held, X.inert));
  const tagFor = (X, trig) => (pol.tag === 'keeper' || pol.tag === 'keeperVoid' || pol.tag === 'keeperDeep' || pol.tag === 'keeperRec') ? keeperTag(X) : (trig || newestActiveLoss(X));
  const write = (X, why, trig, tagOverride) => { if (row) return; row = { kind: 'removal', until: today + 187, tag: tagOverride || tagFor(X, trig), by: X.k, why }; X.wroteTags = X.wroteTags || new Set(); X.wroteTags.add(row.tag);
    C.writes++; if (truthState(today) === 'current') C.wrongWrites.push(`${today}${X.k[0]}:${why}`); };
  const del = (X, why) => { if (truthState(today) === 'lost') C.wrongDeletes.push(`${today}${X.k[0]}:${why}`); row = null; C.deletes++;
    X.undecided = false; if (st(X) === 'current') renew(X, 'after-delete'); };
  const renew = (X, why) => { passUntil = Math.max(passUntil, today + 180); X.myUntil = today + 180; C.renewals.push(`${today}${X.k[0]}`); };
  // Reconciling (one read of cert_list)
  const reconcile = (X, why) => { C.reads++;
    if (row && row.kind === 'switch') X.knowsSwitch = true;
    if (pol.observer && X.knowsSwitch && (!row || row.kind !== 'switch')) { X.knowsSwitch = false; if (!row && st(X) === 'lost') write(X, 'observer'); }
    if (row && row.kind === 'removal') { const s = st(X);
      if (s === 'current') { const holds = X.held.has(row.tag);
        if ((!holds || pol.catchAll) && !X.caught) { X.undecided = true; X.pending = true; }
        else if (holds) del(X, why); else X.undecided = true; // unable: leave, no renew
      } else X.undecided = false; }
    if (pol.twoWay && !row && st(X) === 'lost') { const base = pol.lostDay === 'loss' ? X.lossStoredDay : X.lostDay; if (today - base <= 187) write(X, 'twoWay'); } };
  const storeOne = (X, id) => { const e = ev.get(id); if (X.held.has(id)) return true;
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
      if (truthState(n) !== 'lost') continue; const s = st(X);
      if (s === 'current') C.mNotesProcessedByUnaware++;
      else { C.mNotesDropped++; if (pol.dropWrite && s === 'lost' && !row) { X.dropped = X.dropped || new Set(); X.wroteTags = X.wroteTags || new Set(); let tg = tagFor(X);
        if (pol.cycle) tg = keepers(X).find((k) => !X.dropped.has(k)) || null;
        const used = pol.onceAll ? (X.dropped.has(tg) || X.wroteTags.has(tg)) : X.dropped.has(tg);
        if (tg && (!pol.dropOnce || !used)) { X.dropped.add(tg); write(X, 'drop', undefined, tg); } } } } };
  const actions = cfg.actions || [];
  const doActions = (X, d) => { for (const a of actions) if (a.d <= d && a.by === X.k && !a.done) {
      if (a.act === 'off') { if (row) { row.kind = 'switch'; row.tag = null; row.until = d + 187; } else row = { kind: 'switch', until: d + 187 }; X.knowsSwitch = true; a.done = true; a.doneDay = d; }
      if (a.act === 'on') { if (!actions.some((b) => b.act === 'off' && b.done)) continue; if (pol.catchAll && !X.caught) continue; if (row && row.kind === 'switch') row = null; a.done = true; a.doneDay = d; X.knowsSwitch = false;
        if (st(X) === 'lost') write(X, 'after-restore'); } } };
  const wrong = { open: [], shut: [] };
  for (let d = 1; d <= days; d++) { today = d;
    if (row && d > row.until) row = null;
    for (const X of Object.values(D)) { const S = X.spec.session(d); if (!S) { X.caught = false; X.connected = false; continue; }
      const fresh = S.start === d || !X.connected; X.connected = true;
      if (fresh) { X.caught = false; mailbox(X, d); reconcile(X, 'connect');
        if (S.dark === 'afterReconcile') { doActions(X, d); X.connected = false; continue; }
        const done = catchUp(X, d, S.stopAfter); if (!done) { X.connected = false; continue; }
        doActions(X, d); batch(X);
      } else { mailbox(X, d); catchUp(X, d); if (pol.daily) reconcile(X, 'daily'); doActions(X, d); batch(X); }
      if (S.end === d) X.connected = false; }
    const open = d <= passUntil && !row; const t = truthState(d);
    const offA = actions.find((a) => a.act === 'off' && a.done), onA = actions.find((a) => a.act === 'on' && a.done); const off = !!offA && (!onA || onA.doneDay > d || (onA.doneDay === d && false));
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
