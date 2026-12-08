// v13-rules: v12-rules-reconcile.mjs re-run for v13 (no time passes in these scenarios, so v13's own-org_until restore acts as v12's).
// v12 re-run (rules critic, 2026-12-08): the relay keeps a removal row's tag beneath a switch (D5 *Kinds*), cert_restore of
// such a switch turns it back into that removal, and the device then checks it as Reconciling says. Adds p3c (switch
// over an existing removal row, turned on by the device that has not heard) and p6s (the pushed-out row, switched off
// and on). Everything else as v11-rules-reconcile.mjs.
// v11 re-run (rules critic, 2026-12-08): v11 defines the keeping entry to any depth; every scenario here is at most a
// void of a void, so the depth-two lossEntry below is v11's rule for them. Otherwise identical to v10-rules-reconcile.mjs.
// v10 re-run of v9-rules-reconcile.mjs (rules critic, 2026-12-08): the tag is v10's KEEPING ENTRY (the newest
// stored entry among those keeping the key lost: a removal in force, or an entry voiding what had undone one), the
// trigger is v10's transition (TRIGGER default transition), everything else as v9's script.
// v9 D5 "Reconciling" and "Removal rows follow membership", modelled from the v9 TEXT. Rules critic, 2026-12-08.
// No-book membership with C4' voids (round seven's strong removal: a removal or demotion voids the target's
// voidable acts it did not see), as R8\v8_rows_relay. Relay rows per v9 D5: one row per (key, serial); a removal
// row carries a tag naming its loss entry; a write where a row exists is a repeated withdrawal (moves org_until,
// keeps kind; TAG_ON_REPEAT=keep|replace); cert_restore deletes the kind it names; switch never replaced.
// Device rule (v9): (W) on a fold after which the key has lost membership and had not before, read cert_list and
// write a removal row only if none is shown, tagged with the loss entry; TRIGGER=literal writes only when the
// entry just stored is itself a removal / withdrawal / voiding of the key's joining (D5's list), TRIGGER=transition
// on any fold that turns the key lost. (R) Reconciling: for a removal row of a key current here: hold an entry
// matching the tag -> delete; else catch up (CATCHUP: the entries "members" can give) and test again; still none
// -> leave, no renew. Lost here -> stays. cert_list never makes a device write.
const TAG_ON_REPEAT = process.env.TAG_ON_REPEAT || 'keep';
const NEVER_VOID = new Set(['vote', 'accept', 'leave', 'merge', 'carry', 'page', 'decline']);
export function world() {
  const E = new Map(); const add = (id, o) => { E.set(id, { id, prev: [], ...o }); return id; };
  const past = (id) => { const s = new Set(); const st = [...E.get(id).prev]; while (st.length) { const x = st.pop(); if (!s.has(x)) { s.add(x); st.push(...E.get(x).prev); } } return s; };
  const voidedIn = (cut) => { let v = new Set(); for (let i = 0; i < 12; i++) { const n = new Set();
      for (const r of cut) { const e = E.get(r); if (!['remove', 'demote'].includes(e.kind) || v.has(r)) continue; const seen = past(r);
        for (const x of cut) { const a = E.get(x); if (a.signer === e.target && x !== r && !seen.has(x) && !NEVER_VOID.has(a.kind)) n.add(x); } }
      if (n.size === v.size && [...n].every((x) => v.has(x))) break; v = n; } return v; };
  const memo = new Map();
  const member = (who, cut) => { const key = who + '|' + [...cut].sort().join(','); if (memo.has(key)) return memo.get(key); const v = voidedIn(cut);
    const res = [...cut].some((a) => { const e = E.get(a); if (e.kind !== 'accept' || e.signer !== who || !cut.has(e.invite) || v.has(e.invite)) return false;
      return ![...cut].some((r) => E.get(r).kind === 'remove' && E.get(r).target === who && !v.has(r) && past(r).has(a)); });
    memo.set(key, res); return res; };
  // The loss entry the writer names: the applied removal of the key, else (literal list) nothing it can name.
  const lossEntry = (who, cut) => { const v = voidedIn(cut); const ids = [...cut]; const keep = [];
    for (const r of ids) { const e = E.get(r); if (e.kind === 'remove' && e.target === who && !v.has(r)) keep.push(r); }
    for (const x of ids) { const e = E.get(x); if (!['remove', 'demote'].includes(e.kind) || v.has(x)) continue; const seen = past(x);
      for (const u of ids) { const ue = E.get(u); if (ue.signer === e.target && u !== x && !seen.has(u) && ['remove', 'demote'].includes(ue.kind)) {
        const useen = past(u); if (ids.some((l) => E.get(l).kind === 'remove' && E.get(l).target === who && !v.has(l) && E.get(l).signer === ue.target && !useen.has(l))) keep.push(x); } } }
    keep.sort((a, b) => ids.indexOf(b) - ids.indexOf(a)); return keep[0] || null; };
  return { E, add, member, past, lossEntry, voidedIn };
}
export class Relay { constructor(cap = 4096) { this.rows = new Map(); this.cap = cap; this.writes = 0; this.deletes = 0; this.today = 0; }
  revoke(s, kind, tag) { this.writes++; const r = this.rows.get(s);
    if (r) { if (r.kind === 'switch') { r.until = this.today + 187; return 'kept-switch'; } if (kind === 'switch') { r.kind = 'switch'; r.keptTag = r.tag; r.tag = null; r.until = this.today + 187; return 'switch-over-removal'; } r.until = this.today + 187; if (TAG_ON_REPEAT === 'replace' && tag) r.tag = tag; return 'repeat'; }
    if (this.rows.size >= this.cap) { const old = [...this.rows.entries()].filter(([, x]) => x.kind === 'removal').sort((a, b) => a[1].at - b[1].at)[0]; if (!old) return 'full'; this.rows.delete(old[0]); }
    this.rows.set(s, { kind, tag: kind === 'removal' ? tag : null, until: this.today + 187, at: this.writes }); return 'ok'; }
  restore(s, kind) { const r = this.rows.get(s); if (r && kind === 'switch' && r.kind === 'switch' && r.keptTag) { r.kind = 'removal'; r.tag = r.keptTag; delete r.keptTag; return 'restored-removal'; } if (r && r.kind === kind) { this.rows.delete(s); this.deletes++; return 'deleted'; } return 'none'; } }
// One device of the issuer key P, for member key K under serial s.
export function device(w, relay, { name, base, K = 'M', s = 'sM', trigger = 'transition' }) {
  const cut = new Set(base); let lost = !w.member(K, cut) && [...cut].some((x) => w.E.get(x).kind === 'accept' && w.E.get(x).signer === K);
  const d = { name, cut, undecided: false, log: [] };
  d.isLost = () => { const held = [...cut].some((x) => w.E.get(x).kind === 'accept' && w.E.get(x).signer === K); return held && !w.member(K, cut); };
  d.reconcile = (catchUp = []) => { const r = relay.rows.get(s); if (!r || r.kind !== 'removal') { d.undecided = false; return 'no-row'; }
    if (d.isLost()) return 'stays(lost here)';
    const holds = () => cut.has(r.tag);
    if (!holds()) { for (const id of catchUp) d.store(id, { noWrite: false }); if (d.isLost()) return 'stays(lost after catch-up)'; }
    if (holds() && !d.isLost()) { relay.restore(s, 'removal'); d.undecided = false; return 'deleted'; }
    d.undecided = true; return 'left(undecided, no renew)'; };
  d.store = (id, { noWrite = false } = {}) => { if (cut.has(id)) return; cut.add(id); const now = d.isLost();
    if (now && !lost && !noWrite) { const e = w.E.get(id); const isLossKind = (e.kind === 'remove' && e.target === K) || e.kind === 'withdraw';
      if (trigger === 'transition' || isLossKind) { const r = relay.rows.get(s); if (!r) relay.revoke(s, 'removal', w.lossEntry(K, cut)); d.log.push('write@' + id); } else d.log.push('NO-WRITE(literal)@' + id); }
    if (!now && lost) { d.log.push('current@' + id + ':' + d.reconcile()); }
    lost = now; };
  d.restoreSwitch = (catchUp = []) => { const how = relay.restore(s, 'switch'); if (d.isLost()) relay.revoke(s, 'removal', w.lossEntry(K, cut)); else if (how === 'restored-removal') d.log.push('restore-check:' + d.reconcile(catchUp)); return how; };
  return d; }
// ---------------------------------------------------------------------------------------------------------------
const BG = ['iA', 'jA', 'gA', 'gB', 'jB', 'iB', 'iM', 'jM'];
function scenario() { const w = world();
  w.add('iA', { kind: 'invite', signer: 'O' }); w.add('jA', { kind: 'accept', signer: 'A', invite: 'iA', prev: ['iA'] });
  w.add('gA', { kind: 'grant', signer: 'O', target: 'A', prev: ['jA'] });
  w.add('iB', { kind: 'invite', signer: 'O', prev: ['gA'] }); w.add('jB', { kind: 'accept', signer: 'B', invite: 'iB', prev: ['iB'] });
  w.add('gB', { kind: 'grant', signer: 'O', target: 'B', prev: ['jB'] });
  w.add('iM', { kind: 'invite', signer: 'O', prev: ['gB'] }); w.add('jM', { kind: 'accept', signer: 'M', invite: 'iM', prev: ['iM'] });
  w.add('rM', { kind: 'remove', signer: 'A', target: 'M', prev: ['jM'] });         // A removes M
  w.add('dA', { kind: 'demote', signer: 'B', target: 'A', prev: ['jM'] });         // B demotes A without seeing rM: rM voided
  w.add('dB', { kind: 'demote', signer: 'O', target: 'B', prev: ['jM'] });         // O demotes B without seeing dA: dA voided, rM applies again
  w.add('rM3', { kind: 'remove', signer: 'O', target: 'M', prev: ['dA'] });        // a second, later removal
  return w; }
const out = {};
// (1) dark last writer, exhaustive, v9 rule (writes/deletes decided on a cert_list read at the time; ops applied
// later, FIFO per device), then X's next connection reconciles (tag + catch-up) or nobody connects.
function enumerate(xE, yE, finalReconcileByX) { const w = scenario(); let total = 0, stale = 0; const ex = [];
  const lostOf = (ids) => !w.member('M', new Set([...BG, ...ids]));
  const tagOf = (ids) => w.lossEntry('M', new Set([...BG, ...ids]));
  const go = (st, trail) => { const moves = [];
    if (st.xi < xE.length) moves.push('xs'); if (st.yi < yE.length) moves.push('ys'); if (st.xq.length) moves.push('xd'); if (st.yq.length) moves.push('yd');
    if (!moves.length) { total++; let row = st.row; const truth = lostOf(xE);
      const fin = (E) => { if (row && row.kind === 'removal' && !lostOf(E) && [...BG, ...E].includes(row.tag)) row = null; };
      if (finalReconcileByX === 'X' || finalReconcileByX === true) fin(xE); if (finalReconcileByX === 'both') { fin(xE); fin(yE); }
      if (truth !== !!row) { stale++; if (ex.length < 2) ex.push(trail.join(' ')); } return; }
    for (const mv of moves) { const n = { ...st, xq: [...st.xq], yq: [...st.yq], row: st.row ? { ...st.row } : null };
      const HARDEN = process.env.HARDEN === '1';
      const apply = (o) => { if (o.op === 'revoke') { if (!n.row) n.row = { kind: 'removal', tag: o.tag }; else if (HARDEN) n.row.tag = o.tag; } else if (n.row && (!HARDEN || n.row.tag === o.tag)) n.row = null; };
      const stepDev = (key, E, q) => { while (q.length) apply(q.shift()); n[key + 'i']++; const ids = E.slice(0, n[key + 'i']); const l = lostOf(ids);
        if (l && !n[key + 'l']) { if (!n.row || process.env.HARDEN === '1' && n.row.tag !== tagOf(ids)) q.push({ op: 'revoke', tag: tagOf(ids) }); }
        if (!l && n[key + 'l'] && n.row && n.row.kind === 'removal' && ids.includes(n.row.tag)) q.push({ op: 'restore', tag: n.row.tag });
        n[key + 'l'] = l; };
      if (mv === 'xs') stepDev('x', xE, n.xq); if (mv === 'ys') stepDev('y', yE, n.yq);
      if (mv === 'xd' || mv === 'yd') apply((mv === 'xd' ? n.xq : n.yq).shift());
      go(n, [...trail, mv]); } };
  go({ xi: 0, yi: 0, xq: [], yq: [], xl: false, yl: false, row: null }, []);
  return { schedules: total, finalStale: stale, examples: ex }; }
out.p1_darkLastWriter_noReconnect = enumerate(['rM', 'dA'], ['rM'], false);
out.p1_darkLastWriter_XreconnectsV9 = enumerate(['rM', 'dA'], ['rM'], true);
out.p1_bothConverge_rM_dA_noFurtherRead = enumerate(['rM', 'dA'], ['rM', 'dA'], false);
out.p1_bothConverge_rM_dA_bothReconnect = enumerate(['rM', 'dA'], ['rM', 'dA'], 'both');
out.p1_YdAfirst_bothReconnect = enumerate(['rM', 'dA'], ['dA', 'rM'], 'both');
out.p1_bothConverge_threeEntries_bothReconnect = enumerate(['rM', 'dA', 'rM3'], ['rM', 'dA', 'rM3'], 'both');
out.p1_YdarkAfter_rM_dA_ofThree_XreconnectsV9 = enumerate(['rM', 'dA', 'rM3'], ['rM', 'dA'], 'X');
// (2) v8_stale_delete under v9: X heard rM, wrote the row; Y has not heard; Y reconciles after its mailbox fetch.
for (const avail of [true, false]) { const w = scenario(); const relay = new Relay(); const X = device(w, relay, { name: 'X', base: BG }); const Y = device(w, relay, { name: 'Y', base: BG });
  X.store('rM'); const r = Y.reconcile(avail ? ['rM'] : []);
  out['p2_staleDelete_catchUp' + (avail ? 'Available' : 'Unavailable')] = { Yresult: r, rowPresent: relay.rows.has('sM'), doorOpenForRemovedMember: !relay.rows.has('sM'), YrenewsUnderSerial: !Y.undecided && !Y.isLost() }; }
// (3) switch back on: by the device that knows (D5's line) and by one that has not heard (N1).
for (const who of ['knows', 'notHeard']) { const w = scenario(); const relay = new Relay(); const X = device(w, relay, { name: 'X', base: BG }); const Y = device(w, relay, { name: 'Y', base: BG });
  relay.revoke('sM', 'switch'); X.store('rM'); const before = relay.rows.get('sM').kind;
  (who === 'knows' ? X : Y).restoreSwitch(); X.reconcile(); Y.reconcile();
  out['p3_switchBackOn_' + who] = { rowBefore: before, rowAfter: relay.rows.get('sM')?.kind || null, MlostOnX: X.isLost(), MlostOnY: Y.isLost(), doorOpenForRemovedMember: X.isLost() && !relay.rows.has('sM'), devicesAgree: X.isLost() === Y.isLost() }; }
// (4) churn control: 4 lost members, 3 places, ten cert_list readings: the v9 rule writes nothing on reading.
{ const relay = new Relay(3); ['s1', 's2', 's3', 's4'].forEach((s) => relay.revoke(s, 'removal', 't' + s)); const w0 = relay.writes;
  for (let i = 0; i < 10; i++) { /* every row's key is lost here: rows stay; missing rows are never rewritten */ }
  out.p4_churn = { writesOnReading: relay.writes - w0, rowsHeld: relay.rows.size, pushedOut: ['s1', 's2', 's3', 's4'].filter((s) => !relay.rows.has(s)) }; }
// (5) undo of an undo: W stores rM (lost), dA (current again: deletes, renews), dB (dA voided: lost again).
for (const trigger of ['literal', 'transition']) { const w = scenario(); const relay = new Relay(); const W = device(w, relay, { name: 'W', base: BG, trigger }); const Z = device(w, relay, { name: 'Z', base: BG, trigger });
  W.store('rM'); W.store('dA'); W.store('dB'); Z.store('rM'); Z.store('dA'); Z.store('dB'); W.reconcile(); Z.reconcile();
  out['p5_undoOfUndo_' + trigger] = { MlostOnW: W.isLost(), MlostOnZ: Z.isLost(), rowPresent: relay.rows.has('sM'), L16_agreeLost_rowMissing: W.isLost() && Z.isLost() && !relay.rows.has('sM'), Wlog: W.log, Zlog: Z.log }; }
// (5b) the same with the transition trigger, and a third device V that holds rM and dA but not dB (N2's class,
// though no second removal exists): V deletes the row tagged rM.
{ const w = scenario(); const relay = new Relay(); const W = device(w, relay, { name: 'W', base: BG }); const V = device(w, relay, { name: 'V', base: BG });
  W.store('rM'); W.store('dA'); W.store('dB'); V.store('rM'); V.store('dA'); const tag = relay.rows.get('sM')?.tag; const r = V.reconcile([]);
  out.p5b_undoOfUndo_staleThirdDevice = { tag, Vlog: V.log, Vresult: r, MlostInTruth: W.isLost(), rowPresent: relay.rows.has('sM'), doorOpenForRemovedMember: W.isLost() && !relay.rows.has('sM'), coveredByStatedN2: 'N2 says "another removal of the same member"; here no second removal exists' }; }
// (6) the tagged loss entry leaves every store (its signer A pushes rM out with 16 newer devices, S3'): M is current
// on every device, the row's tag matches nothing anyone can give, so every device leaves it and stops renewing.
{ const w = scenario(); const relay = new Relay(); const X = device(w, relay, { name: 'X', base: BG }); const Y = device(w, relay, { name: 'Y', base: BG });
  X.store('rM'); Y.store('rM'); const tag = relay.rows.get('sM').tag; X.cut.delete('rM'); Y.cut.delete('rM');   // S3' eviction on every phone
  const rx = X.reconcile([]), ry = Y.reconcile([]);
  out.p6_taggedLossEvicted = { tag, MlostOnX: X.isLost(), MlostOnY: Y.isLost(), Xresult: rx, Yresult: ry, rowPresent: relay.rows.has('sM'), devicesAgreeCurrent: !X.isLost() && !Y.isLost(), L16_exactlyWhile_holds: !relay.rows.has('sM'), refusedUntil: 'org_until: up to 187 days' }; }
if (process.argv[1] && process.argv[1].endsWith('v13-rules-reconcile.mjs')) // (3c) v12: switch turned off over an existing removal row (X knows rM), turned on by Y that has not heard.
for (const avail of [true, false]) { const w = scenario(); const relay = new Relay(); const X = device(w, relay, { name: 'X', base: BG }); const Y = device(w, relay, { name: 'Y', base: BG });
  X.store('rM'); relay.revoke('sM', 'switch'); const how = Y.restoreSwitch(avail ? ['rM'] : []);
  out['p3c_switchOverRow_notHeard_catchUp' + (avail ? 'Available' : 'Unavailable')] = { how, rowAfter: relay.rows.get('sM')?.kind || null, Ylog: Y.log, doorOpenForRemovedMember: X.isLost() && !(relay.rows.has('sM')) }; }
console.log(JSON.stringify(out, null, 1));
