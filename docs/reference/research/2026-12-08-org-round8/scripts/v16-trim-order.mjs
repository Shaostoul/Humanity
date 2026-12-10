// v16-trim-order.mjs: V3's trimming when a no-book turn would pass S4 (design v16, V3 and Q8; the v15 rules review,
// finding 6, whose trace orgrules15-absorbed-flood.mjs this re-runs)
//
// v15 (red): "the device leaves out the entries of the signer with the most entries in that set that no other
//   signer's kept entry holds, and repeats (ties by the smaller fingerprint)". Read literally, when the heaviest
//   signer's entries are all held by others' entries (a flood the honest entries carried), a round leaves out nothing
//   and the rule repeats for ever.
// v16: leave out heads one at a time: the head with the most entries no other remaining head holds, ties by the
//   smaller id; the remaining set is the closure of the remaining heads; repeat until S4 admits the turn (its past
//   under MAX_ENTRIES). It always ends: every head holds at least one entry no other head holds (itself), so each round
//   shrinks the set; and it is a function of the stored set (ids are content hashes, so "smaller id" is the same on
//   every phone). If what is left is under VOLUME_FILL the device signs nothing yet (V3).
// Parts: (a) the critic's absorbed flood, exactly as orgrules15-absorbed-flood.mjs builds it (lowered MAX 260);
// (b) an unheld flood (v15-nobook-sigma part 3's shape: the flooder's chain after all other activity), the positive
// control: both rules leave out only the flooder; (c) a sweep of 500 random groups with one to three flooders, some
// carried by closes: does each rule end, and is v16's result the same when the set is walked in another order?
// Deterministic. Run from the round-eight folder: node scripts/v16-trim-order.mjs
const MAX = 260, FILL = Math.round(260 * 8192 / 10000);
function splitmix32(seed) { let s = seed >>> 0; return () => { s = (s + 0x9e3779b9) >>> 0; let z = s; z = Math.imul(z ^ (z >>> 16), 0x85ebca6b) >>> 0; z = Math.imul(z ^ (z >>> 13), 0xc2b2ae35) >>> 0; return ((z ^ (z >>> 16)) >>> 0) / 4294967296; }; }
function makeLog(rnd) {
  const E = [], past = [];
  const add = (e) => { e.n = E.length; e.id = rnd ? Math.floor(rnd() * 2 ** 32) : e.n; E.push(e); const p = new Set(); for (const x of e.prev) { p.add(x); for (const y of past[x]) p.add(y); } past.push(p); return e; };
  const head = new Map(), carried = new Map();
  const sign = (by, kind, targets = [], extra = {}, nameCloses = true) => { const own = head.has(by) ? [head.get(by)] : []; const closes = nameCloses ? E.filter((e) => e.kind === 'close' && !(carried.get(by) || new Set()).has(e.n)).map((e) => e.n) : []; const prev = [...new Set([...own, ...targets, ...closes])]; const e = add({ kind, by, prev, ...extra }); head.set(by, e.n); const c = carried.get(by) || new Set(); for (const x of closes) c.add(x); for (const x of past[e.n]) if (E[x].kind === 'close') c.add(x); carried.set(by, c); return e; };
  return { E, past, add, sign, head };
}
const closure = (L, ids) => { const s = new Set(); for (const x of ids) { s.add(x); for (const y of L.past[x]) s.add(y); } return s; };
const headsOf = (L, S) => { const named = new Set(); for (const x of S) for (const p of L.E[x].prev) named.add(p); return [...S].filter((x) => !named.has(x)); };
function trimV15(L, stored, order) { // the literal v15 reading
  let S = new Set(stored); let rounds = 0;
  while (S.size + 1 >= MAX) {
    if (++rounds > 200) return { ends: false, S };
    const count = new Map(); for (const x of order(S)) count.set(L.E[x].by, (count.get(L.E[x].by) || 0) + 1);
    const heavy = [...count.entries()].sort((a, b) => b[1] - a[1] || (a[0] < b[0] ? -1 : 1))[0][0];
    const kept = [...S].filter((x) => L.E[x].by !== heavy); const held = closure(L, kept);
    const out = [...S].filter((x) => L.E[x].by === heavy && !held.has(x));
    if (!out.length) continue; // nothing left out this round: the rule repeats with the same pick
    for (const x of out) S.delete(x);
    S = closure(L, headsOf(L, S));
  }
  return { ends: true, S };
}
function trimV16(L, stored, order) {
  let H = headsOf(L, order(new Set(stored))); let S = closure(L, H); const cut = [];
  while (S.size + 1 >= MAX) {
    const excl = H.map((h) => { const others = closure(L, H.filter((x) => x !== h)); let c = 0; for (const x of closure(L, [h])) if (!others.has(x)) c++; return [h, c]; });
    excl.sort((a, b) => b[1] - a[1] || L.E[a[0]].id - L.E[b[0]].id);
    if (excl[0][1] < 1) return { ends: false, S, cut };
    const drop = excl[0][0]; cut.push(drop);
    const rest = H.filter((x) => x !== drop); S = closure(L, rest); H = headsOf(L, S);
  }
  return { ends: true, S, cut };
}
const fwd = (S) => [...S].sort((a, b) => a - b), rev = (S) => [...S].sort((a, b) => b - a);
let reds = 0, greens = 0, controls = 0;
// ---- (a) the critic's absorbed flood ----
{
  const L = makeLog(); const { sign, E } = L; const members = ['M1', 'M2', 'M3', 'M4', 'M5'];
  const f = sign('O', 'found'); for (const w of ['A', 'F', ...members]) sign(w, 'accept', [f.n]);
  const q = sign('A', 'question'); for (let i = 0; i < 150; i++) sign('F', 'merge');
  const votes = ['F', 'A', ...members].map((w) => sign(w, 'vote', [q.n])); const close = sign('A', 'close', votes.map((v) => v.n));
  for (let r = 0; r < 25; r++) for (const w of ['A', ...members]) sign(w, 'merge');
  const stored = new Set(E.map((e) => e.n));
  console.log(`(a) The critic's absorbed flood: stored ${stored.size} (flooder F ${E.filter((e) => e.by === 'F').length}), MAX ${MAX}, FILL ${FILL}`);
  const a15 = trimV15(L, stored, fwd); const a16 = trimV16(L, stored, fwd);
  console.log(`  v15 (literal): ${a15.ends ? 'ends, past ' + a15.S.size : 'NEVER ENDS: F is the heaviest signer every round and every F entry is held by others'}`);
  const honestOut = [...stored].filter((x) => !a16.S.has(x) && E[x].by !== 'F');
  console.log(`  v16: ${a16.ends ? 'ends' : 'DOES NOT END'} after leaving out ${a16.cut.length} heads (${a16.cut.map((h) => E[h].by).join(', ')}); T's past ${a16.S.size} (${a16.S.size >= FILL ? 'at least FILL: the turn is signed' : 'under FILL: signs nothing yet'}); F's entries still in it ${[...a16.S].filter((x) => E[x].by === 'F').length}; honest entries left out ${honestOut.length}; the close ${a16.S.has(close.n) ? 'kept' : 'left out'}`);
  console.log('  (a counted flood takes the honest entries that carried it: those members\' newest changes wait for volume v+1, offered to re-sign as P1 rule 9 says; V3 and Q8 say so)');
  if (!a15.ends) reds++; if (a16.ends) greens++;
}
// ---- (b) an unheld flood ----
{
  const L = makeLog(); const { sign, E } = L; const members = ['M1', 'M2', 'M3', 'M4', 'M5'];
  const f = sign('O', 'found'); for (const w of ['A', 'F', ...members]) sign(w, 'accept', [f.n]);
  for (let r = 0; r < 25; r++) for (const w of ['A', ...members]) sign(w, 'merge', [L.head.get(members[r % 5])]);
  for (let i = 0; i < 150; i++) sign('F', 'merge');
  const stored = new Set(E.map((e) => e.n));
  const b15 = trimV15(L, stored, fwd); const b16 = trimV16(L, stored, fwd);
  const onlyF = (r) => r.ends && [...stored].filter((x) => !r.S.has(x)).every((x) => E[x].by === 'F');
  console.log(`\n(b) Positive control, an unheld flood (F's chain after all other activity): stored ${stored.size}`);
  console.log(`  v15: ${b15.ends ? 'ends, past ' + b15.S.size : 'never ends'}; only F's entries left out: ${onlyF(b15)}`);
  console.log(`  v16: ${b16.ends ? 'ends, past ' + b16.S.size : 'never ends'}; only F's entries left out: ${onlyF(b16)}`);
  if (onlyF(b15) && onlyF(b16)) controls++;
}
// ---- (c) the sweep ----
{
  let stuck15 = 0, end16 = 0, same16 = 0, over = 0; const RUNS = 500;
  for (let s = 1; s <= RUNS; s++) {
    const rnd = splitmix32(s * 104729); const L = makeLog(rnd); const { sign, E } = L;
    const people = ['O', 'A', 'M1', 'M2', 'M3', 'M4', 'M5', 'F1', 'F2', 'F3'];
    const f = sign('O', 'found'); for (const w of people.slice(1)) sign(w, 'accept', [f.n]);
    const nf = 1 + Math.floor(rnd() * 3); const floods = people.slice(7, 7 + nf);
    let qs = [];
    while (E.length < 300 + Math.floor(rnd() * 60)) {
      const r = rnd();
      if (r < 0.3) { const F = floods[Math.floor(rnd() * floods.length)]; for (let i = 0; i < 1 + Math.floor(rnd() * 12); i++) sign(F, 'merge', [], {}, false); }
      else if (r < 0.4) qs.push(sign(people[Math.floor(rnd() * 7)], 'question').n);
      else if (r < 0.55 && qs.length) { const qq = qs[Math.floor(rnd() * qs.length)]; sign(people[Math.floor(rnd() * people.length)], 'vote', [qq], {}, false); }
      else if (r < 0.62) { const vs = E.filter((e) => e.kind === 'vote').slice(-8).map((e) => e.n); if (vs.length) sign(rnd() < 0.5 ? 'O' : 'A', 'close', vs); }
      else { const w = people[Math.floor(rnd() * 7)]; const o = people[Math.floor(rnd() * people.length)]; sign(w, 'merge', L.head.has(o) ? [L.head.get(o)] : []); }
    }
    const stored = new Set(E.map((e) => e.n)); if (stored.size + 1 < MAX) continue; over++;
    if (!trimV15(L, stored, fwd).ends) stuck15++;
    const x = trimV16(L, stored, fwd), y = trimV16(L, stored, rev);
    if (x.ends && x.S.size + 1 < MAX) end16++;
    if (x.S.size === y.S.size && [...x.S].every((z) => y.S.has(z))) same16++;
  }
  console.log(`\n(c) Sweep of ${RUNS} random groups (one to three flooders, some carried by closes); ${over} passed MAX`);
  console.log(`  v15 (literal) never ends in ${stuck15} of ${over}`);
  console.log(`  v16 ends under the cap in ${end16} of ${over}, and gives the same set walked in reverse order in ${same16} of ${over}`);
  if (stuck15 > 0) reds++; if (end16 === over && same16 === over) greens++;
}
console.log(`\nSummary: the unheld-flood control leaves out only the flooder under both (${controls} of 1); v15's literal rule fails to end in ${reds} of 2 checks; v16 ends, deterministically, in ${greens} of 2.`);
