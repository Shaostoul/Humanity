// v17-trim-order.mjs: what a no-book turn leaves out when S4 would refuse it (design v17, V3's trimming, V-i, Q8; the v16
// rules review, finding 1, whose traces orgrules16-trim-steer.mjs and orgrules16-trim-fix-sweep.mjs this re-runs).
//
// v16 (red): heads one at a time, the head with the most entries no other remaining head holds, ties by the smaller id.
//   A flooder controls both: a flood spread over many small heads goes last (S3' keeps 16 devices a signer), and a flood
//   head naming an honest entry takes that entry's chain with it.
// fix (the critic's line): one signer at a time, first each signer who is not a current member, then the signer with the
//   most entries no other signer's remaining entry holds (ties by the smaller fingerprint); each time only that signer's
//   entries no other signer's remaining entry holds.
// v17: the critic's signer-at-a-time step, with the signers ranked in tiers judged in the writer's current state (the fold
//   of everything of volume v it stores): (0) signers who are not members there other than by leaving (D5's lost keys,
//   and keys never admitted); (1) everyone else who is not a leader: members ranked member, and people who left;
//   (2) leaders (the owner, roles above member, during a dispute its takers), the owner after the others, the turn's
//   writer last of all. Within a tier, the most entries no other signer's remaining entry holds first, ties by the
//   smaller fingerprint. At every step the first signer in that order with such an entry is left out, so a lost key's
//   entry that a left-out entry had held goes before anyone else's.
// Model: the critic's (orgrules16-trim-steer): lowered caps MAX 260, FILL 213; honest entries follow P1 rule 2 (own
// heads, targets, closes not yet carried on from); entries carry a device; the fold: founding owner O, accept, assign
// by the owner, invite and remove by the owner or an organiser, leave, and C4' (a removal by the owner voids its target's
// removals, invitations, assignments and closes not in its past). The writer is O unless a part says otherwise.
// Parts: (A) the control, one unheld chain; (B) to (E) the critic's scenarios; (F) puppets each flooding less than an
// honest member's newest entries (the residual v17 states); (G) an organiser who removed a member and then left (the
// critic's fix leaves out the removal and the leave first); (H) the counted flood of v16-trim-order part (a), and the
// same with members' unheld entries too few, where a leader's newest entries go last; (I) 500 random groups mixing the
// critic's flood shapes (a removed organiser's flood over 1 to 16 devices, a member's flood naming the owner's newest
// act, puppets, a puppet chain naming an honest member's head): ends, closed, the same set in either walking order,
// and Sigma sound (R removed, H1 a member, P not); (J) the 500 groups of v16-trim-order part (c): ends, closed, same.
// Deterministic. Run from the round-eight folder: node scripts/v17-trim-order.mjs
const MAX = 260, FILL = 213;
function splitmix32(seed) { let s = seed >>> 0; return () => { s = (s + 0x9e3779b9) >>> 0; let z = s; z = Math.imul(z ^ (z >>> 16), 0x85ebca6b) >>> 0; z = Math.imul(z ^ (z >>> 13), 0xc2b2ae35) >>> 0; return ((z ^ (z >>> 16)) >>> 0) / 4294967296; }; }
function makeLog() {
  const E = [], past = [];
  const add = (e) => { e.n = E.length; const p = new Set(); for (const x of e.prev) { p.add(x); for (const y of past[x]) p.add(y); } E.push(e); past.push(p); return e; };
  const head = new Map(), carried = new Map();
  const key = (by, dev) => by + '#' + (dev || 0);
  const sign = (by, kind, { targets = [], dev = 0, from, extra = {}, closes = true } = {}) => {
    const k = key(by, dev);
    const own = from !== undefined ? (from === null ? [] : [from]) : head.has(k) ? [head.get(k)] : head.has(key(by, 0)) ? [head.get(key(by, 0))] : [];
    const cl = closes ? E.filter((e) => e.kind === 'close' && !(carried.get(by) || new Set()).has(e.n)).map((e) => e.n) : [];
    const e = add({ by, dev, kind, prev: [...new Set([...own, ...targets, ...cl])], ...extra });
    head.set(k, e.n); const c = carried.get(by) || new Set(); for (const x of cl) c.add(x); for (const x of past[e.n]) if (E[x].kind === 'close') c.add(x); carried.set(by, c);
    return e;
  };
  return { E, past, add, sign, head };
}
const closure = (L, ids) => { const s = new Set(); for (const x of ids) { s.add(x); for (const y of L.past[x]) s.add(y); } return s; };
const headsOf = (L, S) => { const named = new Set(); for (const x of S) for (const p of L.E[x].prev) named.add(p); return [...S].filter((x) => !named.has(x)); };
const isClosed = (L, S) => [...S].every((x) => L.E[x].prev.every((p) => S.has(p)));
function fold(L, S) {
  const ids = [...S].sort((a, b) => a - b); const E = L.E;
  const voided = new Set();
  for (const n of ids) { const e = E[n]; if (e.kind === 'remove' && e.by === 'O') for (const m of ids) { const f = E[m]; if (f.by === e.who && ['remove', 'invite', 'assign', 'close'].includes(f.kind) && !L.past[n].has(m) && m !== n) voided.add(m); } }
  const role = new Map(), invited = new Set(), left = new Set(); let owner = null;
  for (const n of ids) {
    const e = E[n]; if (voided.has(n)) continue;
    const above = (k) => k === owner || role.get(k) === 'organiser';
    if (e.kind === 'found') { owner = e.by; role.set(e.by, 'member'); }
    else if (e.kind === 'accept') { if (e.viaFounding || invited.has(e.by)) { role.set(e.by, 'member'); left.delete(e.by); } }
    else if (e.kind === 'assign' && e.by === owner && role.has(e.who)) role.set(e.who, e.role);
    else if (e.kind === 'invite' && above(e.by)) invited.add(e.who);
    else if (e.kind === 'remove' && above(e.by) && e.who !== owner && role.has(e.who)) role.delete(e.who);
    else if (e.kind === 'leave' && role.has(e.by) && e.by !== owner) { role.delete(e.by); left.add(e.by); }
  }
  return { role, owner, left };
}
// v16: heads one at a time (exclusive counts computed by how many remaining heads hold each entry)
function trimV16(L, S0, walk) {
  let S = closure(L, headsOf(L, new Set(walk(S0)))); const cut = [];
  while (S.size + 1 >= MAX) {
    const H = headsOf(L, S); const cnt = new Map();
    for (const h of H) for (const x of [h, ...L.past[h]]) if (S.has(x)) cnt.set(x, (cnt.get(x) || 0) + 1);
    const ex = H.map((h) => [h, [h, ...L.past[h]].filter((x) => S.has(x) && cnt.get(x) === 1).length]);
    ex.sort((a, b) => b[1] - a[1] || a[0] - b[0]);
    const drop = ex[0][0]; cut.push(L.E[drop].by + '#' + L.E[drop].dev + '(' + ex[0][1] + ')');
    S = closure(L, H.filter((x) => x !== drop));
  }
  return { S, cut, ends: true };
}
function unheld(L, S) {
  const foreign = new Set();
  for (const y of S) { const by = L.E[y].by; for (const x of L.past[y]) if (S.has(x) && L.E[x].by !== by) foreign.add(x); }
  const m = new Map(); for (const x of S) if (!foreign.has(x)) { const b = L.E[x].by; if (!m.has(b)) m.set(b, []); m.get(b).push(x); }
  return m;
}
// signer-at-a-time: rank(b) gives the tier (smaller first); fix: 0 for non-current, 1 otherwise; v17: tiers above
function trimSigner(L, S0, rank, walk) {
  let S = new Set(walk(S0)); const cut = []; let steps = 0;
  while (S.size + 1 >= MAX) {
    if (++steps > 2000) return { S, cut, ends: false };
    const u = unheld(L, S); if (!u.size) return { S, cut, ends: false };
    const cands = [...u.entries()].sort((a, b) => rank(a[0]) - rank(b[0]) || b[1].length - a[1].length || (a[0] < b[0] ? -1 : 1));
    const [b, out] = cands[0]; cut.push(b + '(' + out.length + ')'); for (const x of out) S.delete(x);
  }
  return { S, cut, ends: true };
}
const rankFix = (st) => (k) => (st.role.has(k) ? 1 : 0);
const rankV17 = (st, writer) => (k) => {
  if (!st.role.has(k) && !st.left.has(k)) return 0;          // lost, or never admitted
  if (!st.role.has(k)) return 1;                              // left: ranked with members
  if (k === writer) return 4;
  if (k === st.owner) return 3;
  if (st.role.get(k) === 'organiser') return 2;
  return 1;
};
const fwd = (S) => [...S].sort((a, b) => a - b), rev = (S) => [...S].sort((a, b) => b - a);
const HONEST = ['O', 'A', 'H1', 'H2', 'M1', 'M2', 'M3'];
function baseGroup() {
  const L = makeLog(); const { sign, E } = L;
  const f = sign('O', 'found');
  for (const w of ['A', 'R', 'H1', 'H2', 'M1', 'M2', 'M3', 'F', 'Q1', 'Q2']) sign(w, 'accept', { targets: [f.n], extra: { viaFounding: true } });
  const gR = sign('O', 'assign', { extra: { who: 'R', role: 'organiser' } });
  const q = sign('O', 'question', { targets: E.filter((e) => e.kind === 'accept').map((e) => e.n) });
  const votes = ['A', 'H1', 'H2', 'M1', 'M2', 'M3', 'O'].map((w) => sign(w, 'vote', { targets: [q.n] }));
  sign('O', 'close', { targets: votes.map((v) => v.n) });
  const rOld = L.head.get('R#0');
  const h1join = E.find((e) => e.kind === 'accept' && e.by === 'H1');
  sign('R', 'remove', { targets: [h1join.n], from: rOld, extra: { who: 'H1' }, closes: false });
  const inv = sign('R', 'invite', { extra: { who: 'P' }, closes: false });
  sign('P', 'accept', { targets: [inv.n], from: null, closes: false });
  return { L, gR, rOld };
}
function build(sc) {
  const { L, gR, rOld } = baseGroup(); const { sign } = L;
  const honestRounds = sc === 'F' ? 32 : 32, oNewest = 39;
  for (let r = 0; r < honestRounds; r++) for (const w of ['A', 'H1', 'H2', 'M1', 'M2', 'M3']) sign(w, 'merge');
  for (let i = 0; i < oNewest; i++) sign('O', 'merge');
  const removal = sign('O', 'remove', { targets: [gR.n], extra: { who: 'R' } });
  if (sc === 'A') { for (let i = 0; i < 70; i++) sign('R', 'merge', { dev: 1, from: i ? undefined : rOld, closes: false }); }
  if (sc === 'B') { for (let d = 1; d <= 15; d++) for (let i = 0; i < 5; i++) sign('R', 'merge', { dev: d, from: i ? undefined : rOld, closes: false }); }
  if (sc === 'C') { const fHead = L.head.get('F#0'); sign('F', 'merge', { dev: 1, targets: [removal.n], from: fHead, closes: false }); for (let i = 0; i < 34; i++) sign('F', 'merge', { dev: 1, closes: false }); }
  if (sc === 'D') { for (const w of ['Q1', 'Q2']) { const h = L.head.get(w + '#0'); for (let d = 1; d <= 13; d++) for (let i = 0; i < 3; i++) sign(w, 'merge', { dev: d, from: i ? undefined : h, closes: false }); } }
  if (sc === 'F') { for (const w of ['Q1', 'Q2']) { const h = L.head.get(w + '#0'); for (let d = 1; d <= 13; d++) for (let i = 0; i < 2; i++) sign(w, 'merge', { dev: d, from: i ? undefined : h, closes: false }); } }
  return { L, removal };
}
const show = (st) => `R ${st.role.get('R') || 'not a member'}, H1 ${st.role.has('H1') ? 'member' : 'NOT a member'}, P ${st.role.has('P') ? 'MEMBER' : 'not a member'}`;
const results = [];
function runAll(label, L, all, writer, judge) {
  const st = fold(L, all);
  console.log(`\n${label}: stored ${all.size} (MAX ${MAX}, FILL ${FILL}); the writer ${writer}'s state: ${judge.show(st)}`);
  const out = {};
  for (const [name, r] of [['v16', trimV16(L, all, fwd)], ['fix', trimSigner(L, all, rankFix(st), fwd)], ['v17', trimSigner(L, all, rankV17(st, writer), fwd)]]) {
    const sig = fold(L, r.S); const ok = r.ends && r.S.size >= FILL && judge.ok(sig, r.S);
    const honestOut = [...all].filter((x) => !r.S.has(x) && HONEST.includes(L.E[x].by)).length;
    console.log(`  ${name.padEnd(3)}: leaves out ${r.cut.join(', ')}; past ${r.S.size}${r.S.size >= FILL ? '' : ' (under FILL)'}; honest entries left out ${honestOut}; Sigma: ${judge.show(sig)}${judge.extra ? judge.extra(r.S) : ''} -> ${ok ? 'sound' : 'WRONG'}`);
    out[name] = { ok, honestOut };
  }
  return out;
}
let reds = 0, greens = 0, controls = 0, checks = 0, redChecks = 0, greenChecks = 0;
const tally = (o, kind) => { checks++; if (kind === 'control') { if (o.v16.ok && o.fix.ok && o.v17.ok) controls++; } else if (kind === 'v16red') { redChecks++; greenChecks++; if (!o.v16.ok) reds++; if (o.v17.ok) greens++; } else if (kind === 'fixred') { redChecks++; greenChecks++; if (!o.fix.ok) reds++; if (o.v17.ok) greens++; } else if (kind === 'bothred') { redChecks++; greenChecks++; if (!o.v16.ok && !o.fix.ok) reds++; if (o.v17.ok) greens++; } };
const steer = { show, ok: (sig) => !sig.role.has('R') && sig.role.has('H1') && !sig.role.has('P') };
const labels = { A: '(A) Positive control: R, removed by O\'s newest act, floods one unheld chain of 70', B: '(B) split: R floods 15 devices x 5 entries (each chain shorter than O\'s newest 40)', C: '(C) capture: member F floods one chain of 35 whose first entry names O\'s removal of R', D: '(D) puppets Q1, Q2 (current members) flood 13 devices x 3 each (39 each, under O\'s 40)', F: '(F) puppets Q1, Q2 flood 13 devices x 2 each (26 each, under every honest member\'s 32): the residual v17 states' };
for (const sc of ['A', 'B', 'C', 'D', 'F']) {
  const { L, removal } = build(sc); const all = new Set(L.E.map((e) => e.n));
  const o = runAll(labels[sc], L, all, 'O', { ...steer, extra: (S) => `; O's removal of R ${S.has(removal.n) ? 'kept' : 'LEFT OUT'}` });
  tally(o, sc === 'A' ? 'control' : sc === 'B' || sc === 'C' ? 'v16red' : sc === 'D' ? 'bothred' : 'none');
  if (sc === 'F') console.log(`  (F is the residual V-i states: under v17 Sigma is sound and no leader's entry is left out, but ${o.v17.honestOut} honest members' newest entries wait for volume v+1, offered to their signers to sign again)`);
}
// (E) liveness: the owner is away for good after making Z an organiser (O's newest act); Z's device turns at its rung.
{
  const L = makeLog(); const { sign, E } = L; const f = sign('O', 'found');
  for (const w of ['Z', 'H1', 'H2', 'M1', 'M2', 'M3', 'F']) sign(w, 'accept', { targets: [f.n], extra: { viaFounding: true } });
  const q = sign('O', 'question', { targets: E.filter((e) => e.kind === 'accept').map((e) => e.n) });
  const votes = ['Z', 'H1', 'H2', 'M1', 'M2', 'M3', 'O'].map((w) => sign(w, 'vote', { targets: [q.n] }));
  sign('O', 'close', { targets: votes.map((v) => v.n) });
  for (let i = 0; i < 30; i++) sign('O', 'merge');
  const gZ = sign('O', 'assign', { extra: { who: 'Z', role: 'organiser' } });
  for (let r = 0; r < 38; r++) for (const w of ['Z', 'H1', 'H2', 'M1', 'M2', 'M3']) sign(w, 'merge');
  const fHead = L.head.get('F#0'); sign('F', 'merge', { dev: 1, targets: [gZ.n], from: fHead, closes: false });
  for (let i = 0; i < 29; i++) sign('F', 'merge', { dev: 1, closes: false });
  const all = new Set(E.map((e) => e.n));
  const o = runAll('(E) liveness: O made Z an organiser as O\'s newest act and is away; F floods one chain of 30 naming that entry; Z writes', L, all, 'Z', { show: (st) => `Z ${st.role.get('Z') || 'not a member'}`, ok: (sig) => sig.role.get('Z') === 'organiser' });
  tally(o, 'v16red');
}
// (G) an organiser who removed a member and then left
{
  const L = makeLog(); const { sign, E } = L; const f = sign('O', 'found');
  for (const w of ['A', 'R', 'H1', 'H2', 'M1', 'M2', 'M3']) sign(w, 'accept', { targets: [f.n], extra: { viaFounding: true } });
  sign('O', 'assign', { extra: { who: 'R', role: 'organiser' } });
  const q = sign('O', 'question', { targets: E.filter((e) => e.kind === 'accept').map((e) => e.n) });
  const votes = ['A', 'R', 'H1', 'H2', 'M1', 'M2', 'M3', 'O'].map((w) => sign(w, 'vote', { targets: [q.n] }));
  sign('O', 'close', { targets: votes.map((v) => v.n) });
  const h1join = E.find((e) => e.kind === 'accept' && e.by === 'H1');
  sign('R', 'remove', { targets: [h1join.n], extra: { who: 'H1' } });   // R, an organiser, removes H1 (valid, from its own copy)
  sign('R', 'leave');                                                    // and later leaves the group
  for (let r = 0; r < 48; r++) for (const w of ['A', 'H2', 'M1', 'M2', 'M3']) sign(w, 'merge'); // O away; honest chains pass the cap
  const all = new Set(E.map((e) => e.n));
  const o = runAll('(G) organiser R removed H1, then left; O comes back and turns (no flood: honest chains alone pass the cap)', L, all, 'O', { show: (st) => `R ${st.role.get('R') || 'not a member'}, H1 ${st.role.has('H1') ? 'MEMBER' : 'not a member'}`, ok: (sig) => !sig.role.has('R') && !sig.role.has('H1') });
  tally(o, 'fixred');
}
// (H) the counted flood (v16-trim-order part (a)), with A an organiser who closes; and with A's own chain long and the
// members' chains short, so only a leader's newest entries remain to leave out
for (const [label, memberRounds, aExtra] of [['(H1) the counted flood of v16-trim-order part (a): a close by organiser A counted F\'s flood of 150', 25, 0], ['(H2) the same with members\' chains of 5 and A\'s of 70: members\' unheld entries are too few', 5, 70]]) {
  const L = makeLog(); const { sign, E } = L; const members = ['M1', 'M2', 'M3', 'M4', 'M5'];
  const f = sign('O', 'found'); for (const w of ['A', 'F', ...members]) sign(w, 'accept', { targets: [f.n], extra: { viaFounding: true } });
  sign('O', 'assign', { extra: { who: 'A', role: 'organiser' } });
  const q = sign('A', 'question'); for (let i = 0; i < 150; i++) sign('F', 'merge', { closes: false });
  const votes = ['F', 'A', ...members].map((w) => sign(w, 'vote', { targets: [q.n] })); const close = sign('A', 'close', { targets: votes.map((v) => v.n) });
  for (let r = 0; r < memberRounds; r++) for (const w of members) sign(w, 'merge');
  for (let i = 0; i < 25 + aExtra; i++) sign('A', 'merge');
  const all = new Set(E.map((e) => e.n)); const st = fold(L, all);
  const r = trimSigner(L, all, rankV17(st, 'O'), fwd);
  const order = r.cut.map((c) => c.replace(/\(.*/, ''));
  const firstLeader = order.findIndex((b) => b === 'A');
  const membersBefore = firstLeader < 0 || order.slice(0, firstLeader).length >= 0;
  const u0 = unheld(L, all); const memberUnheld = members.reduce((n, m) => n + (u0.get(m) || []).length, 0);
  const aOut = [...all].filter((x) => !r.S.has(x) && E[x].by === 'A').length;
  console.log(`\n${label}: stored ${all.size}; v17 leaves out ${r.cut.join(', ')}; past ${r.S.size}; the close ${r.S.has(close.n) ? 'kept' : 'LEFT OUT'}; organiser A's entries left out ${aOut}${firstLeader >= 0 ? ` (only after every member's ${memberUnheld} unheld entries: ${order.slice(0, firstLeader).every((b) => members.includes(b) || b === 'F') && members.every((m) => !(u0.get(m) || []).length || order.slice(0, firstLeader).includes(m)) ? 'yes' : 'NO'})` : ''}`);
  if (label.startsWith('(H1)')) { const v16 = trimV16(L, all, fwd); console.log(`  v16 on the same group: past ${v16.S.size}, honest left out ${[...all].filter((x) => !v16.S.has(x) && E[x].by !== 'F').length}; v17 honest left out ${[...all].filter((x) => !r.S.has(x) && E[x].by !== 'F').length} (a flood a close counted is honest history: no order can separate them, Q8 says so)`); }
}
// (I) 500 random groups mixing the critic's flood shapes
{
  const RUNS = 500; const z = () => ({ ends: 0, closed: 0, same: 0, sound: 0, fill: 0 }); const stat = { v16: z(), fix: z(), v17: z() }; let over = 0, leaderOut17 = 0;
  for (let s = 1; s <= RUNS; s++) {
    const rnd = splitmix32(s * 7919 + 17); const ri = (a, b) => a + Math.floor(rnd() * (b - a + 1));
    const { L, gR, rOld } = baseGroup(); const { sign } = L;
    const rounds = ri(18, 34);
    for (let r = 0; r < rounds; r++) for (const w of ['A', 'H1', 'H2', 'M1', 'M2', 'M3']) if (rnd() < 0.9) sign(w, 'merge');
    for (let i = 0; i < ri(15, 45); i++) sign('O', 'merge');
    const removal = sign('O', 'remove', { targets: [gR.n], extra: { who: 'R' } });
    const shapes = { R: rnd() < 0.6, F: rnd() < 0.4, Q: rnd() < 0.6, QA: rnd() < 0.3 };
    if (shapes.R) { const devs = ri(1, 16), per = ri(1, 8); for (let d = 1; d <= devs; d++) for (let i = 0; i < per; i++) sign('R', 'merge', { dev: d, from: i ? undefined : rOld, closes: false }); }
    if (shapes.F) { const fHead = L.head.get('F#0'); sign('F', 'merge', { dev: 1, targets: [removal.n], from: fHead, closes: false }); for (let i = 0; i < ri(5, 40); i++) sign('F', 'merge', { dev: 1, closes: false }); }
    if (shapes.Q) for (const w of ['Q1', 'Q2'].slice(0, ri(1, 2))) { const h = L.head.get(w + '#0'); const devs = ri(1, 13), per = ri(1, 4); for (let d = 1; d <= devs; d++) for (let i = 0; i < per; i++) sign(w, 'merge', { dev: d, from: i ? undefined : h, closes: false }); }
    if (shapes.QA) { const h = L.head.get('Q1#0'); sign('Q1', 'merge', { dev: 14, targets: [L.head.get('A#0')], from: h, closes: false }); for (let i = 0; i < ri(5, 30); i++) sign('Q1', 'merge', { dev: 14, closes: false }); }
    while (L.E.length + 1 < MAX + 5) sign('R', 'merge', { dev: 16, from: L.head.has('R#16') ? undefined : rOld, closes: false });
    const all = new Set(L.E.map((e) => e.n)); over++;
    const st = fold(L, all);
    for (const [name, f] of [['v16', (w) => trimV16(L, all, w)], ['fix', (w) => trimSigner(L, all, rankFix(st), w)], ['v17', (w) => trimSigner(L, all, rankV17(st, 'O'), w)]]) {
      const x = f(fwd), y = f(rev);
      if (x.ends && x.S.size + 1 < MAX) stat[name].ends++;
      if (isClosed(L, x.S)) stat[name].closed++;
      if (x.S.size === y.S.size && [...x.S].every((z) => y.S.has(z))) stat[name].same++;
      const sig = fold(L, x.S); if (steer.ok(sig)) stat[name].sound++; if (x.S.size >= FILL) stat[name].fill++;
      if (name === 'v17' && [...all].some((z) => !x.S.has(z) && (L.E[z].by === 'O'))) leaderOut17++;
    }
  }
  console.log(`\n(I) ${RUNS} random groups with the critic's flood shapes mixed at random (stored past MAX in all ${over}):`);
  for (const name of ['v16', 'fix', 'v17']) console.log(`  ${name}: ends under the cap ${stat[name].ends}, closed ${stat[name].closed}, the same set walked in reverse ${stat[name].same}, Sigma sound (R removed, H1 a member, P not) ${stat[name].sound}; past at least FILL (else the device signs nothing yet, V3) ${stat[name].fill}`);
  console.log(`  v17 left out an entry of the owner (a leader) in ${leaderOut17} of ${over}`);
  checks++; if (stat.v16.sound < over) reds++; if (stat.v17.sound === over && stat.v17.ends === over && stat.v17.closed === over && stat.v17.same === over) greens++; redChecks++; greenChecks++;
}
// (J) v16-trim-order part (c)'s 500 groups (no removals: every signer current; O owner, A an organiser who closes)
{
  const RUNS = 500; let over = 0, ends = 0, same = 0, closed = 0;
  for (let s = 1; s <= RUNS; s++) {
    const rnd = splitmix32(s * 104729); const L = makeLog(); const { sign, E } = L;
    const people = ['O', 'A', 'M1', 'M2', 'M3', 'M4', 'M5', 'F1', 'F2', 'F3'];
    const f = sign('O', 'found'); for (const w of people.slice(1)) sign(w, 'accept', { targets: [f.n], extra: { viaFounding: true } });
    sign('O', 'assign', { extra: { who: 'A', role: 'organiser' } });
    const nf = 1 + Math.floor(rnd() * 3); const floods = people.slice(7, 7 + nf); const qs = [];
    while (E.length < 300 + Math.floor(rnd() * 60)) {
      const r = rnd();
      if (r < 0.3) { const F = floods[Math.floor(rnd() * floods.length)]; for (let i = 0; i < 1 + Math.floor(rnd() * 12); i++) sign(F, 'merge', { closes: false }); }
      else if (r < 0.4) qs.push(sign(people[Math.floor(rnd() * 7)], 'question').n);
      else if (r < 0.55 && qs.length) { const qq = qs[Math.floor(rnd() * qs.length)]; sign(people[Math.floor(rnd() * people.length)], 'vote', { targets: [qq], closes: false }); }
      else if (r < 0.62) { const vs = E.filter((e) => e.kind === 'vote').slice(-8).map((e) => e.n); if (vs.length) sign(rnd() < 0.5 ? 'O' : 'A', 'close', { targets: vs }); }
      else { const w = people[Math.floor(rnd() * 7)]; const o = people[Math.floor(rnd() * people.length)]; sign(w, 'merge', { targets: L.head.has(o + '#0') ? [L.head.get(o + '#0')] : [] }); }
    }
    const all = new Set(E.map((e) => e.n)); if (all.size + 1 < MAX) continue; over++;
    const st = fold(L, all); const x = trimSigner(L, all, rankV17(st, 'O'), fwd), y = trimSigner(L, all, rankV17(st, 'O'), rev);
    if (x.ends && x.S.size + 1 < MAX) ends++; if (isClosed(L, x.S)) closed++;
    if (x.S.size === y.S.size && [...x.S].every((z) => y.S.has(z))) same++;
  }
  console.log(`\n(J) v16-trim-order part (c)'s generator, 500 groups, ${over} past MAX: v17 ends under the cap in ${ends}, leaves a closed set in ${closed}, the same set walked in reverse in ${same}`);
  checks++; greenChecks++; if (ends === over && closed === over && same === over) greens++;
}
console.log(`\nSummary: the control (A) is sound under v16, the critic's fix and v17 (${controls} of 1); red (v16 on B, C, E and the random mix; the fix on D and G, both on D) in ${reds} of ${redChecks} checks; v17 green in ${greens} of ${greenChecks} (B, C, D, E, G, the random mix, and the end, closed and order checks on v16's own generator); (F) and (H) print what v17 still leaves out (V-i).`);
