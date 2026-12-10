// orgrules16-trim-steer.mjs (v16 rules critic): can a flooder choose what V3's trimming leaves out of a no-book turn?
// Model: lowered caps as v16-trim-order (MAX 260, FILL 213). Honest entries follow P1 rule 2 (own heads, targets,
// closes not yet carried on from; no optional absorption). Entries carry a device; S3' keeps 16 devices per signer.
// Fold: founding owner O; accept; O assigns R organiser; removal by owner/organiser of a non-owner member; invite by
// owner/organiser, accepted by the invitee; C4' strong removal: a removal of X voids X's voidable acts (remove, invite,
// assign, close) not in the removal's own past (5.4 (ii)).
// Trimming rules compared:
//   v16 (design V3): heads one at a time, the head with the most entries no other remaining head holds, ties by smaller
//     id; the remaining set is the closure of the remaining heads; repeat until past+1 < MAX.
//   v15c (v15's by-signer words, read charitably so they end): the signer with the most entries no other signer's
//     remaining entry holds, ties by name; leave out only those entries of that signer.
//   fix: v15c, but signers who are not current members in the writer's state first.
// Scenarios: (A) control, an unheld one-chain flood; (B) split: the removed organiser R floods over 15 devices, each
// chain shorter than the owner's newest head; (C) capture: a member's single flood chain whose first entry names the
// owner's newest entry (the removal of R); (D) puppets: two current members each flood less than the owner's newest
// head (the residual that remains under the fix). In every scenario R, removed by O's newest act, has signed from an
// old copy (as organiser) a removal of honest H1 and an invitation of puppet P (P accepted).
const MAX = 260, FILL = 213;
function makeLog() {
  const E = [], past = [];
  const add = (e) => { e.n = E.length; const p = new Set(); for (const x of e.prev) { p.add(x); for (const y of past[x]) p.add(y); } E.push(e); past.push(p); return e; };
  const head = new Map(); const carried = new Map();
  const key = (by, dev) => by + '#' + (dev || 0);
  const sign = (by, kind, { targets = [], dev = 0, from, extra = {}, closes = true } = {}) => {
    const k = key(by, dev); const own = from !== undefined ? (from === null ? [] : [from]) : head.has(k) ? [head.get(k)] : head.has(key(by, 0)) ? [head.get(key(by, 0))] : [];
    const cl = closes ? E.filter((e) => e.kind === 'close' && !(carried.get(by) || new Set()).has(e.n)).map((e) => e.n) : [];
    const e = add({ by, dev, kind, prev: [...new Set([...own, ...targets, ...cl])], ...extra });
    head.set(k, e.n); const c = carried.get(by) || new Set(); for (const x of cl) c.add(x); for (const x of past[e.n]) if (E[x].kind === 'close') c.add(x); carried.set(by, c);
    return e;
  };
  return { E, past, add, sign, head };
}
const closure = (L, ids) => { const s = new Set(); for (const x of ids) { s.add(x); for (const y of L.past[x]) s.add(y); } return s; };
const headsOf = (L, S) => { const named = new Set(); for (const x of S) for (const p of L.E[x].prev) named.add(p); return [...S].filter((x) => !named.has(x)); };
function fold(L, S) {
  const ids = [...S].sort((a, b) => a - b); const E = L.E;
  // pass 1: removals that apply (by the owner here), to work out C4' voids
  const voided = new Set();
  for (const n of ids) { const e = E[n]; if (e.kind === 'remove' && e.by === 'O') for (const m of ids) { const f = E[m]; if (f.by === e.who && ['remove', 'invite', 'assign', 'close'].includes(f.kind) && !L.past[n].has(m) && m !== n) voided.add(m); } }
  const role = new Map(); let owner = null; const invited = new Set();
  for (const n of ids) {
    const e = E[n]; if (voided.has(n)) continue;
    const above = (k) => k === owner || role.get(k) === 'organiser';
    if (e.kind === 'found') { owner = e.by; role.set(e.by, 'member'); }
    else if (e.kind === 'accept') { if (e.viaFounding || invited.has(e.by)) role.set(e.by, 'member'); }
    else if (e.kind === 'assign' && e.by === owner && role.has(e.who)) role.set(e.who, e.role);
    else if (e.kind === 'invite' && above(e.by)) invited.add(e.who);
    else if (e.kind === 'remove' && above(e.by) && e.who !== owner && role.has(e.who)) role.delete(e.who);
  }
  return { role, owner };
}
function trimV16(L, S0) {
  let H = headsOf(L, S0); let S = closure(L, H); const cut = [];
  while (S.size + 1 >= MAX) {
    const ex = H.map((h) => { const others = closure(L, H.filter((x) => x !== h)); let c = 0; for (const x of closure(L, [h])) if (!others.has(x)) c++; return [h, c]; });
    ex.sort((a, b) => b[1] - a[1] || a[0] - b[0]); const drop = ex[0][0]; cut.push(L.E[drop].by + '#' + L.E[drop].dev + '(' + ex[0][1] + ')');
    H = H.filter((x) => x !== drop); S = closure(L, H); H = headsOf(L, S);
  }
  return { S, cut };
}
function trimSigner(L, S0, nonCurrentFirst, current) {
  let S = new Set(S0); const cut = [];
  while (S.size + 1 >= MAX) {
    const bySigner = new Map(); for (const x of S) { const b = L.E[x].by; if (!bySigner.has(b)) bySigner.set(b, []); bySigner.get(b).push(x); }
    const unheld = (b) => { const others = [...S].filter((x) => L.E[x].by !== b); const held = closure(L, others); return bySigner.get(b).filter((x) => !held.has(x)); };
    const cands = [...bySigner.keys()].map((b) => [b, unheld(b)]).filter(([, u]) => u.length > 0);
    cands.sort((a, b) => (nonCurrentFirst ? (current.has(a[0]) - current.has(b[0])) : 0) || b[1].length - a[1].length || (a[0] < b[0] ? -1 : 1));
    const [b, out] = cands[0]; cut.push(b + '(' + out.length + ')'); for (const x of out) S.delete(x);
  }
  return { S, cut };
}
function build(scenario) {
  const L = makeLog(); const { sign, E } = L;
  const f = sign('O', 'found');
  const people = ['A', 'R', 'H1', 'H2', 'M1', 'M2', 'M3', 'F', 'Q1', 'Q2'];
  for (const w of people) sign(w, 'accept', { targets: [f.n], extra: { viaFounding: true } });
  const gR = sign('O', 'assign', { extra: { who: 'R', role: 'organiser' } });
  const q = sign('O', 'question', { targets: E.filter((e) => e.kind === 'accept').map((e) => e.n) }); // P1 rule 2: names every member's joining
  const votes = ['A', 'H1', 'H2', 'M1', 'M2', 'M3', 'O'].map((w) => sign(w, 'vote', { targets: [q.n] }));
  sign('O', 'close', { targets: votes.map((v) => v.n) });
  // R, from its old copy (as organiser; before or after the removal, it does not matter: the removal will not see it)
  const rOld = L.head.get('R#0');
  const h1join = E.find((e) => e.kind === 'accept' && e.by === 'H1');
  sign('R', 'remove', { targets: [h1join.n], from: rOld, extra: { who: 'H1' }, closes: false });
  const inv = sign('R', 'invite', { extra: { who: 'P' }, closes: false });
  sign('P', 'accept', { targets: [inv.n], from: null, closes: false });
  // honest activity after the close (each chain names only its own head: P1 rule 2)
  for (let r = 0; r < 32; r++) for (const w of ['A', 'H1', 'H2', 'M1', 'M2', 'M3']) sign(w, 'merge');
  for (let i = 0; i < 39; i++) sign('O', 'merge');
  const removal = sign('O', 'remove', { targets: [gR.n], extra: { who: 'R' } }); // O's newest act
  // the flood
  if (scenario === 'A') { for (let i = 0; i < 70; i++) sign('R', 'merge', { dev: 1, from: i ? undefined : rOld, closes: false }); }
  if (scenario === 'B') { for (let d = 1; d <= 15; d++) for (let i = 0; i < 5; i++) sign('R', 'merge', { dev: d, from: i ? undefined : rOld, closes: false }); }
  if (scenario === 'C') { // a current member F holds O's removal (as every member does) and floods one chain naming it
    const fHead = L.head.get('F#0'); sign('F', 'merge', { dev: 1, targets: [removal.n], from: fHead, closes: false });
    for (let i = 0; i < 34; i++) sign('F', 'merge', { dev: 1, closes: false });
  }
  if (scenario === 'D') { for (const w of ['Q1', 'Q2']) { const h = L.head.get(w + '#0'); for (let d = 1; d <= 13; d++) for (let i = 0; i < 3; i++) sign(w, 'merge', { dev: d, from: i ? undefined : h, closes: false }); } }
  return { L, removal };
}
const show = (st) => `R ${st.role.get('R') || 'not a member'}, H1 ${st.role.has('H1') ? 'member' : 'NOT a member'}, P ${st.role.has('P') ? 'MEMBER' : 'not a member'}`;
const labels = { A: '(A) control: R floods one unheld chain of 70', B: '(B) split: R floods 15 devices x 5 entries (each chain shorter than O\'s newest 40)', C: '(C) capture: member F floods one chain of 35 whose first entry names O\'s removal of R', D: '(D) puppets Q1, Q2 (current members) flood 13 devices x 3 each (39 each, under O\'s 40)' };
let summary = [];
for (const sc of ['A', 'B', 'C', 'D']) {
  const { L, removal } = build(sc); const all = new Set(L.E.map((e) => e.n));
  const st = fold(L, all); const current = new Set([...st.role.keys()]);
  console.log(`\n${labels[sc]}: stored ${all.size} (MAX ${MAX}, FILL ${FILL}); the writer's own state: ${show(st)}`);
  for (const [name, r] of [['v16 ', trimV16(L, all)], ['v15c', trimSigner(L, all, false, current)], ['fix ', trimSigner(L, all, true, current)]]) {
    const sig = fold(L, r.S); const keptRemoval = r.S.has(removal.n);
    const honestOut = [...all].filter((x) => !r.S.has(x) && ['O', 'A', 'H1', 'H2', 'M1', 'M2', 'M3'].includes(L.E[x].by)).length;
    const ok = r.S.size >= FILL && keptRemoval && !sig.role.has('R') && sig.role.has('H1') && !sig.role.has('P');
    console.log(`  ${name}: leaves out ${r.cut.join(', ')}; past ${r.S.size}${r.S.size >= FILL ? '' : ' (under FILL)'}; O's removal of R ${keptRemoval ? 'kept' : 'LEFT OUT'}; honest entries left out ${honestOut}; Sigma: ${show(sig)} -> ${ok ? 'sound' : 'WRONG'}`);
    summary.push([sc, name.trim(), ok]);
  }
}
const cnt = (rule) => summary.filter(([, n, ok]) => n === rule && ok).map(([s]) => s).join('') || 'none';
console.log(`\nSummary: scenarios where Sigma keeps R removed, H1 a member and P out: v16 ${cnt('v16')}; v15c ${cnt('v15c')}; fix ${cnt('fix')} (of A, B, C, D).`);

// (E) liveness: the owner is away for good after making Z an organiser (O's newest act); Z's device turns at its rung.
// A member F floods one chain naming O's newest entry. Is Z still above member in the trimmed past (S2's validity of
// Z's turn), or does rule 7's self-check refuse it, so no turn comes?
{
  const L = makeLog(); const { sign, E } = L; const f = sign('O', 'found');
  for (const w of ['Z', 'H1', 'H2', 'M1', 'M2', 'M3', 'F']) sign(w, 'accept', { targets: [f.n], extra: { viaFounding: true } });
  const q = sign('O', 'question', { targets: E.filter((e) => e.kind === 'accept').map((e) => e.n) });
  const votes = ['Z', 'H1', 'H2', 'M1', 'M2', 'M3', 'O'].map((w) => sign(w, 'vote', { targets: [q.n] }));
  sign('O', 'close', { targets: votes.map((v) => v.n) });
  for (let i = 0; i < 30; i++) sign('O', 'merge');
  const gZ = sign('O', 'assign', { extra: { who: 'Z', role: 'organiser' } }); // the owner's newest act, then away
  for (let r = 0; r < 38; r++) for (const w of ['Z', 'H1', 'H2', 'M1', 'M2', 'M3']) sign(w, 'merge');
  const fHead = L.head.get('F#0'); sign('F', 'merge', { dev: 1, targets: [gZ.n], from: fHead, closes: false });
  for (let i = 0; i < 29; i++) sign('F', 'merge', { dev: 1, closes: false });
  const all = new Set(E.map((e) => e.n)); const st = fold(L, all); const current = new Set([...st.role.keys()]);
  console.log(`\n(E) liveness: O made Z an organiser as O's newest act and is away; F floods one chain of 30 naming that entry: stored ${all.size}; the writer Z's state: Z ${st.role.get('Z')}`);
  for (const [name, r] of [['v16 ', trimV16(L, all)], ['fix ', trimSigner(L, all, true, current)]]) {
    const sig = fold(L, r.S);
    console.log(`  ${name}: leaves out ${r.cut.join(', ')}; past ${r.S.size}${r.S.size >= FILL ? '' : ' (under FILL)'}; Z in the trimmed past: ${sig.role.get('Z') || 'not a member'} -> ${sig.role.get('Z') === 'organiser' ? 'Z\'s turn valid (S2)' : 'Z\'s turn INVALID: rule 7 refuses it; with the owner away for good no turn ever comes'}`);
  }
}
