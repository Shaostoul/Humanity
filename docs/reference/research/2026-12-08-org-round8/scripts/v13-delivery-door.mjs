// v13 delta check (delivery critic, 2026-12-08): v12-delivery-door.mjs plus policy v13 = D5 Kinds as v13 writes it (the switch keeps the
// removal row's tag and its OWN org_until as under_until; cert_restore brings the row back with that org_until while it is ahead, else
// deletes the switch; the device reads cert_list at once and checks the row; an undecided device is blocked only while that row stands).
// This is v11stack exactly; v13lazy checks the returned row only at the next regular read.
// v12 delta check (delivery critic, 2026-12-08): v11-delivery-door.mjs plus policy v12 (D5 Kinds as v12 writes it: the tag kept beneath a
// switch, cert_restore of that switch turning the row back into the removal with the LATER org_until, and the device then checking it
// at once) and v12lazy (the same, checked only at the next regular read). Earlier header follows.
// v11 delta check (delivery critic, 2026-12-08). The v10 model (v10-delivery-door.mjs) plus v11's rules as written:
//  - keeping entry to ANY depth: keeping(x) = x in force and (x is a loss, or x voided some u whose voiding had
//    undone some y with keeping(y))   [D5 *Removal rows*]
//  - dropped-note write: the drop MARKS (no read); at the next regular read (connect after mailbox, daily, before a
//    batch, and the undo-event read) a marked serial with no row gets a row naming the newest keeping entry this
//    device has not yet named in a dropped-note write (turning-lost writes do not count); a found row clears the mark
//    and spends nothing; once every keeping entry is named, no more dropped-note writes; marks and named tags persist.
//  - as written, "until it has decided" and "unable ... neither renews nor resends" hold for the row; once the row is
//    gone the device is no longer blocked (flag undecidedPerRow).
// Fix candidates (flags): rearm (days after which a named tag may be named again), swForget (forget named tags of a
// serial when this device toggles its switch or finds a switch row at a read), stack (relay keeps the removal row,
// tag and org_until under a switch; cert_restore of that switch puts the removal row back).
import { writeFileSync } from 'node:fs';
const P = {
  v9:        { trigger: 'literal',    tag: 'trigger', daily: false },
  v10fix:    { trigger: 'transition', tag: 'keeper1', daily: true, dropMark: true, dropOnceTag: true },
  v11:       { trigger: 'transition', tag: 'keeperN', daily: true, dropMark: true, rotate: true, undecidedPerRow: true },
  v11sticky: { trigger: 'transition', tag: 'keeperN', daily: true, dropMark: true, rotate: true },               // model's v10 reading: "unable" blocks renewal for good
  v11d1:     { trigger: 'transition', tag: 'keeper1', daily: true, dropMark: true, rotate: true, undecidedPerRow: true }, // v11 with v10's one-level keeping entry
  v11mem:    { trigger: 'transition', tag: 'keeperN', daily: true, dropMark: true, rotate: true, undecidedPerRow: true, forgetOnConnect: true }, // named tags in memory only (what (g) prevents)
  v11lit:    { trigger: 'transition', tag: 'keeperN', daily: true, dropMark: true, rotate: true, undecidedPerRow: true, writeEvenIfCurrent: true }, // "if no row holds a marked serial it writes one", read without "still lost"
  v11rearm7: { trigger: 'transition', tag: 'keeperN', daily: true, dropMark: true, rotate: true, undecidedPerRow: true, rearm: 7 },
  v11loose:  { trigger: 'transition', tag: 'keeperN', daily: true, dropMark: true, rotate: true, undecidedPerRow: true, loose: true }, // 'had undone a loss' read without 'still in force'
  v12:       { trigger: 'transition', tag: 'keeperN', daily: true, dropMark: true, rotate: true, undecidedPerRow: true, stack: true, laterUntil: true },
  v12lazy:   { trigger: 'transition', tag: 'keeperN', daily: true, dropMark: true, rotate: true, undecidedPerRow: true, stack: true, laterUntil: true, lazyCheck: true },
  v13:       { trigger: 'transition', tag: 'keeperN', daily: true, dropMark: true, rotate: true, undecidedPerRow: true, stack: true },
  v13lazy:   { trigger: 'transition', tag: 'keeperN', daily: true, dropMark: true, rotate: true, undecidedPerRow: true, stack: true, lazyCheck: true },
  v11sw:     { trigger: 'transition', tag: 'keeperN', daily: true, dropMark: true, rotate: true, undecidedPerRow: true, swForget: true },
  v11stack:  { trigger: 'transition', tag: 'keeperN', daily: true, dropMark: true, rotate: true, undecidedPerRow: true, stack: true },
};
export const POLICIES = Object.keys(P);
export function run(cfg, polName) {
  const pol = P[polName];
  const { events, devices, days = 420, passUntil0 = 180, mSends = () => false, truthView } = cfg;
  const ev = new Map(events.map((e) => [e.id, e]));
  let row = null, passUntil = passUntil0;
  const C = { writes: 0, dropWrites: 0, deletes: 0, wrongDeletes: [], wrongWrites: [], reads: 0, catchUps: 0, mNotesProcessedByUnaware: 0, mNotesDropped: 0, renewals: [], log: [] };
  const truthHeld = (d) => new Set(events.filter((e) => e.d <= d).map((e) => e.id));
  const activeIn = (id, held, inert) => { if (!held.has(id) || inert.has(id)) return false;
    for (const f of held) { const e = ev.get(f); if (e.voids && e.voids.includes(id) && activeIn(f, held, inert)) return false; } return true; };
  const stateOf = (held, inert = new Set()) => { if (![...held].some((id) => ev.get(id).kind === 'join' && activeIn(id, held, inert))) return 'none';
    for (const id of held) if (ev.get(id).kind === 'loss' && activeIn(id, held, inert)) return 'lost'; return 'current'; };
  const truthState = (d) => stateOf(truthHeld(d), truthView ? devices[truthView].inert || new Set() : new Set());
  const D = {};
  for (const [k, spec] of Object.entries(devices)) D[k] = { k, spec, held: new Set(), order: [], inert: spec.inert || new Set(), parked: [],
    undecided: false, pending: false, caught: false, myUntil: passUntil0, seenNotes: new Set(), named: new Map(), marked: false };
  const st = (X) => stateOf(X.held, X.inert);
  let today = 0;
  // keeping entries
  const keepingSet = (X) => { const memo = new Map();
    const keeping = (id) => { if (memo.has(id)) return memo.get(id); memo.set(id, false); const e = ev.get(id); let r = false;
      if (activeIn(id, X.held, X.inert)) { if (e.kind === 'loss') r = true;
        else if (e.voids) for (const u of e.voids) { const ue = ev.get(u); if (!ue || !ue.voids || !X.held.has(u)) continue;
          for (const y of ue.voids) { const ye = ev.get(y); if (!ye) continue;
            if (pol.tag === 'keeper1' ? (ye.kind === 'loss' && activeIn(y, X.held, X.inert)) : (pol.loose && ye.kind === 'loss' ? X.held.has(y) : keeping(y))) r = true; } } }
      memo.set(id, r); return r; };
    return [...X.held].filter(keeping).sort((a, b) => X.order.indexOf(b) - X.order.indexOf(a)); };   // newest stored first
  const newestActiveLoss = (X) => [...X.order].reverse().find((id) => ev.get(id).kind === 'loss' && activeIn(id, X.held, X.inert));
  const tagFor = (X, trig) => pol.tag === 'trigger' ? (trig || newestActiveLoss(X)) : keepingSet(X)[0];
  const write = (X, why, trig, tagOverride) => { if (row) return; row = { kind: 'removal', until: today + 187, tag: tagOverride !== undefined ? tagOverride : tagFor(X, trig), by: X.k, why };
    C.writes++; C.log.push(`${today}${X.k[0]}:w(${why},${row.tag})`); if (truthState(today) === 'current') C.wrongWrites.push(`${today}${X.k[0]}:${why}`); };
  const del = (X, why) => { if (truthState(today) === 'lost') C.wrongDeletes.push(`${today}${X.k[0]}:${why}`); C.log.push(`${today}${X.k[0]}:del(${row.tag})`); row = null; C.deletes++;
    X.undecided = false; if (st(X) === 'current') renew(X, 'after-delete'); };
  const renew = (X, why) => { passUntil = Math.max(passUntil, today + 180); X.myUntil = today + 180; C.renewals.push(`${today}${X.k[0]}`); };
  const markStep = (X) => { if (!X.marked) return; X.marked = false;
    if (row) return;                                         // a found row clears the mark and spends nothing
    if (st(X) !== 'lost' && !pol.writeEvenIfCurrent) return;
    const keep = keepingSet(X);
    if (pol.dropOnceTag) { const tg = keep[0]; if (tg && !X.named.has(tg)) { X.named.set(tg, today); C.dropWrites++; write(X, 'drop-mark', null, tg); } return; }
    const free = keep.filter((id) => !X.named.has(id) || (pol.rearm && today - X.named.get(id) >= pol.rearm));
    if (free.length) { X.named.set(free[0], today); C.dropWrites++; write(X, 'drop-mark', null, free[0]); }
    else if (pol.writeEvenIfCurrent && st(X) !== 'lost' && keep.length === 0) { C.dropWrites++; write(X, 'drop-mark-nothing-kept', null, null); } };
  // Reconciling (one read of cert_list)
  const reconcile = (X, why) => { C.reads++;
    if (pol.swForget && row && row.kind === 'switch') X.named.clear();
    if (pol.dropMark) markStep(X);
    if (row && row.kind === 'removal') { const s = st(X);
      if (s === 'current') { const holds = X.held.has(row.tag);
        if (!holds && !X.caught) { X.undecided = true; X.pending = true; }
        else if (holds) del(X, why); else X.undecided = true; // unable: leave, no renew
      } else X.undecided = false; }
    else if (pol.undecidedPerRow) X.undecided = false; };
  const storeOne = (X, id) => { const e = ev.get(id); if (X.held.has(id)) return true;
    if ((e.past || []).some((p) => !X.held.has(p))) { if (!X.parked.includes(id)) X.parked.push(id); return false; }
    const before = st(X); X.held.add(id); X.order.push(id); const after = st(X);
    const fire = pol.trigger === 'literal' ? (e.kind === 'loss' && after === 'lost') : (before !== 'lost' && after === 'lost');
    if (fire) { C.reads++; if (!row) write(X, 'on-store', id); }
    if (before === 'lost' && after === 'current') reconcile(X, 'undo-event');
    X.parked = X.parked.filter((p) => !X.held.has(p)); for (const p of [...X.parked]) storeOne(X, p);
    return true; };
  const mailbox = (X, d) => { for (const e of events) if (e.d <= d && d - e.d <= 7 && (!X.spec.mailboxGets || X.spec.mailboxGets(e, d))) storeOne(X, e.id);
    processNotes(X, d); };
  const catchUp = (X, d, stopAfter) => { C.catchUps++; const list = (X.spec.catchOrder ? X.spec.catchOrder.map((id) => ev.get(id)) : events).filter((e) => e.d <= d && X.spec.gets(e, d));
    for (const e of list) { storeOne(X, e.id); if (stopAfter && e.id === stopAfter) return false; }
    X.caught = true; if (X.pending) { X.pending = false; reconcile(X, 'after-catch-up'); } return true; };
  const batch = (X) => { if (st(X) !== 'current') return; const due = X.myUntil - today < 90;
    if (!due) return; reconcile(X, 'before-batch'); if (st(X) === 'current' && !row && !X.undecided) renew(X, 'due'); };
  const notes = [];
  const processNotes = (X, d) => { for (const n of notes) if (!X.seenNotes.has(n) && d - n <= 7 && n <= d) { X.seenNotes.add(n);
      const s = st(X), removedAtSend = truthState(n) === 'lost';
      if (s === 'current') { if (removedAtSend) C.mNotesProcessedByUnaware++; continue; }
      if (s !== 'lost') continue;
      if (removedAtSend) C.mNotesDropped++;
      if (pol.dropMark) X.marked = true; } };
  const actions = cfg.actions || [];
  const doActions = (X, d) => { for (const a of actions) if (a.d <= d && a.by === X.k && !a.done) {
      if (a.prev && !actions.find((b) => b.id === a.prev && b.done)) continue;
      if (a.act === 'off') { if (row && row.kind === 'removal') row = { kind: 'switch', until: d + 187, under: pol.stack ? row : null }; else if (row) row.until = d + 187; else row = { kind: 'switch', until: d + 187 };
        if (pol.swForget) X.named.clear(); a.done = true; a.doneDay = d; C.log.push(`${d}${X.k[0]}:off`); }
      else if (a.act === 'on') { if (!actions.some((b) => b.act === 'off' && b.done && b.doneDay <= d && (!a.prev || b.id === a.prev))) continue;
        if (row && row.kind === 'switch') row = (pol.stack && row.under && (pol.laterUntil || row.under.until >= d)) ? (pol.laterUntil ? { ...row.under, until: Math.max(row.under.until, row.until) } : row.under) : null;
        if (pol.swForget) X.named.clear(); a.done = true; a.doneDay = d; C.log.push(`${d}${X.k[0]}:on`);
        if (st(X) === 'lost') write(X, 'after-restore'); else if (pol.stack && !pol.lazyCheck && row && row.kind === 'removal') reconcile(X, 'after-restore'); } } };
  const wrong = { open: [], shut: [] };
  for (let d = 1; d <= days; d++) { today = d;
    if (row && d > row.until) row = null;
    for (const X of Object.values(D)) { const S = X.spec.session(d); if (!S) { X.caught = false; X.connected = false; continue; }
      const fresh = S.start === d || !X.connected; X.connected = true;
      if (fresh) { X.caught = false; if (pol.forgetOnConnect) X.named.clear(); mailbox(X, d); reconcile(X, 'connect');
        if (S.dark === 'afterReconcile') { doActions(X, d); X.connected = false; continue; }
        const done = catchUp(X, d, S.stopAfter); if (!done) { X.connected = false; continue; }
        doActions(X, d); batch(X);
      } else { mailbox(X, d); catchUp(X, d); if (pol.daily) reconcile(X, 'daily'); doActions(X, d); batch(X); }
      if (S.end === d) X.connected = false; }
    const open = d <= passUntil && !row; const t = truthState(d);
    // the person's switch: off from the first 'off' done until an 'on' done after it, per cycle
    let off = false; for (const a of actions) if (a.act === 'off' && a.done && a.doneDay <= d) { const on = actions.find((b) => b.act === 'on' && b.done && b.prev === a.id) || (!a.id && actions.find((b) => b.act === 'on' && b.done && !b.prev)); if (!on || on.doneDay > d) off = true; }
    if (mSends(d) && open) notes.push(d);
    if ((t === 'lost' || off) && open) wrong.open.push(d); else if (t === 'current' && !off && row) wrong.shut.push(d);
  }
  const span = (a) => a.length ? `${a.length} d (${a[0]}..${a[a.length - 1]})` : 'none';
  return { open: span(wrong.open), openDays: wrong.open.length, shut: span(wrong.shut), shutDays: wrong.shut.length, writes: C.writes, dropWrites: C.dropWrites, deletes: C.deletes,
    wrongDeletes: C.wrongDeletes.join(' ') || '-', wrongWrites: C.wrongWrites.length, reads: C.reads, catchUps: C.catchUps,
    unawareProcessed: C.mNotesProcessedByUnaware, dropped: C.mNotesDropped, log: C.log.join(' '), passUntil };
}
export const daily = (a, b) => (d) => (d >= a && d <= b ? { start: d, end: d } : null);
export const held = (a, b) => (d) => (d >= a && d <= b ? { start: a, end: b } : null);
export const once = (x, extra = {}) => (d) => (d === x ? { start: x, end: x, ...extra } : null);
export const any = (...fs) => (d) => { for (const f of fs) { const r = f(d); if (r) return r; } return null; };
export const all = () => true;
